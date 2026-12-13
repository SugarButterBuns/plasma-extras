/*
    SPDX-License-Identifier: GPL-2.0-or-later
*/

#include "formats.h"

#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QRegularExpression>

#include <algorithm>
#include <tuple>

using namespace Qt::StringLiterals;

namespace
{
// ALSA's format names, as used in /proc/asound, to PipeWire's
QString fromAlsaName(const QString &name)
{
    static const QMap<QString, QString> names{
        {u"S16_LE"_s, u"S16LE"_s},
        {u"S24_3LE"_s, u"S24LE"_s},
        {u"S24_LE"_s, u"S24_32LE"_s},
        {u"S32_LE"_s, u"S32LE"_s},
    };
    return names.value(name);
}

// Sorts by bit depth, then rate, and keeps one format for each combination,
// preferring the ordinary ones over those with separate channels
QList<Format> tidy(QList<Format> formats)
{
    const auto key = [](const Format &format) {
        return std::tuple(format.bits, format.rate, format.name.endsWith(u'P'), format.name);
    };
    std::sort(formats.begin(), formats.end(), [&key](const Format &a, const Format &b) {
        return key(a) < key(b);
    });
    const auto last = std::unique(formats.begin(), formats.end(), [](const Format &a, const Format &b) {
        return a.bits == b.bits && a.rate == b.rate;
    });
    formats.erase(last, formats.end());
    return formats;
}

QList<int> ratesBetween(int min, int max)
{
    QList<int> rates;
    for (int rate : {44100, 48000, 88200, 96000, 176400, 192000, 352800, 384000, 705600, 768000}) {
        if (rate >= min && rate <= max) {
            rates << rate;
        }
    }
    return rates.isEmpty() ? QList<int>{max} : rates;
}

// pw-dump writes a choice as {"default": x, "alt1": x, "alt2": y} or {"default": x, "min": y, "max": z},
// and a single value as just the value
QJsonArray alternatives(const QJsonValue &value)
{
    if (!value.isObject()) {
        return {value};
    }
    QJsonArray result;
    const QJsonObject choice = value.toObject();
    for (auto it = choice.begin(); it != choice.end(); ++it) {
        if (it.key().startsWith("alt"_L1)) {
            result << it.value();
        }
    }
    return result.isEmpty() ? QJsonArray{choice["default"_L1]} : result;
}

QList<Format> parseEnumFormat(const QJsonArray &params)
{
    QList<Format> formats;
    for (const QJsonValue &param : params) {
        if (param["mediaSubtype"_L1].toString() != "raw"_L1) {
            continue; // Passthrough and DSD
        }
        const QJsonValue rate = param["rate"_L1];
        QList<int> rates;
        if (rate["min"_L1].isDouble()) {
            rates = ratesBetween(rate["min"_L1].toInt(), rate["max"_L1].toInt());
        } else {
            for (const QJsonValue &value : alternatives(rate)) {
                rates << value.toInt();
            }
        }
        for (const QJsonValue &name : alternatives(param["format"_L1])) {
            const int bits = Formats::bitsOf(name.toString());
            for (int value : std::as_const(rates)) {
                if (bits > 0 && value > 0) {
                    formats << Format{name.toString(), bits, value};
                }
            }
        }
    }
    return tidy(formats);
}
}

int Formats::bitsOf(const QString &name)
{
    // The ones ending in P keep each channel separate, which a few sound cards need
    static const QMap<QString, int> bits{
        {u"S16LE"_s, 16},
        {u"S16P"_s, 16},
        {u"S24LE"_s, 24},
        {u"S24P"_s, 24},
        {u"S24_32LE"_s, 24},
        {u"S24_32P"_s, 24},
        {u"S32LE"_s, 32},
        {u"S32P"_s, 32},
    };
    return bits.value(name);
}

QList<Device> Formats::parseDump(const QByteArray &json)
{
    QList<Device> devices;
    const QJsonArray objects = QJsonDocument::fromJson(json).array();
    for (const QJsonValue &object : objects) {
        const QJsonValue info = object["info"_L1];
        const QJsonValue props = info["props"_L1];
        const QString mediaClass = props["media.class"_L1].toString();
        const bool output = mediaClass == "Audio/Sink"_L1;
        if ((!output && mediaClass != "Audio/Source"_L1) || !props["factory.name"_L1].toString().startsWith("api.alsa.pcm."_L1)) {
            continue; // Not a sound card: Bluetooth picks its own format, and virtual devices have none
        }

        // Numbers are strings in some PipeWire versions
        const auto number = [&props](QLatin1StringView key, int fallback) {
            bool ok = false;
            const int value = props[key].toVariant().toInt(&ok);
            return ok ? value : fallback;
        };
        Device device;
        device.name = props["node.name"_L1].toString();
        device.description = props["node.description"_L1].toString(device.name);
        device.output = output;
        device.card = number("alsa.card"_L1, number("api.alsa.pcm.card"_L1, -1));
        device.pcm = number("alsa.device"_L1, 0);
        device.channels = number("audio.channels"_L1, 0);
        device.formats = parseEnumFormat(info["params"_L1]["EnumFormat"_L1].toArray());
        devices << device;
    }
    std::stable_sort(devices.begin(), devices.end(), [](const Device &a, const Device &b) {
        return a.output != b.output ? a.output : a.description.localeAwareCompare(b.description) < 0;
    });
    return devices;
}

QList<Format> Formats::parseUsbStream(const QString &text, bool output, int channels)
{
    struct Setting {
        QStringList names{};
        int channels = 0;
        int bits = 0;
        QList<int> rates{};
    };
    QList<Setting> settings;
    bool inSection = false;
    const auto lines = QStringView(text).split(u'\n');
    for (const QStringView line : lines) {
        const QStringView trimmed = line.trimmed();
        const auto value = [&trimmed](QLatin1StringView key) {
            return trimmed.mid(key.size()).trimmed().toString();
        };
        if (trimmed == "Playback:"_L1 || trimmed == "Capture:"_L1) {
            inSection = (trimmed == "Playback:"_L1) == output;
        } else if (!inSection) {
            continue;
        } else if (trimmed.startsWith("Format:"_L1)) {
            settings << Setting{.names = value("Format:"_L1).split(u' ', Qt::SkipEmptyParts)};
        } else if (settings.isEmpty()) {
            continue;
        } else if (trimmed.startsWith("Channels:"_L1)) {
            settings.last().channels = value("Channels:"_L1).toInt();
        } else if (trimmed.startsWith("Bits:"_L1)) {
            settings.last().bits = value("Bits:"_L1).toInt();
        } else if (trimmed.startsWith("Rates:"_L1)) {
            // "48000, 96000" or "8000 - 48000 (continuous)"
            static const QRegularExpression range(u"^(\\d+) - (\\d+)"_s);
            const QString rates = value("Rates:"_L1);
            if (const auto match = range.match(rates); match.hasMatch()) {
                settings.last().rates = ratesBetween(match.captured(1).toInt(), match.captured(2).toInt());
            } else {
                for (const QString &rate : rates.split(u',')) {
                    settings.last().rates << rate.trimmed().toInt();
                }
            }
        }
    }

    // Some devices have extra surround modes with other rates than the stereo mode in use
    const bool channelsListed = std::ranges::any_of(settings, [channels](const Setting &setting) {
        return setting.channels == channels;
    });
    QList<Format> formats;
    for (const Setting &setting : std::as_const(settings)) {
        if (channelsListed && setting.channels != channels) {
            continue;
        }
        for (const QString &alsaName : setting.names) {
            const QString name = fromAlsaName(alsaName);
            // A 32 bit format often carries only 24 bits of sound
            const int bits = name.isEmpty() ? 0 : setting.bits > 0 ? std::min(setting.bits, bitsOf(name)) : bitsOf(name);
            for (int rate : setting.rates) {
                if (bits > 0 && rate > 0) {
                    formats << Format{name, bits, rate};
                }
            }
        }
    }
    return tidy(formats);
}

LiveStream Formats::parseLive(const QString &hwParams, const QString &status)
{
    static const QRegularExpression format(u"^format: (\\S+)"_s, QRegularExpression::MultilineOption);
    static const QRegularExpression channels(u"^channels: (\\d+)"_s, QRegularExpression::MultilineOption);
    static const QRegularExpression rate(u"^rate: (\\d+)"_s, QRegularExpression::MultilineOption);

    LiveStream live;
    live.alsaName = format.match(hwParams).captured(1);
    const QString name = fromAlsaName(live.alsaName);
    live.format = {name, bitsOf(name), rate.match(hwParams).captured(1).toInt()};
    live.channels = channels.match(hwParams).captured(1).toInt();
    live.running = live.isOpen() && status.startsWith("state: RUNNING"_L1);
    return live;
}

QString Formats::toRules(const QMap<QString, Format> &choices)
{
    QString text = u"# Written by System Settings > Sound Format. Your edits here would be overwritten.\n"
                   "monitor.alsa.rules = [\n"_s;
    for (auto it = choices.begin(); it != choices.end(); ++it) {
        QString name = it.key();
        name.replace(u'\\', "\\\\"_L1).replace(u'"', "\\\""_L1);
        const QString rate = QString::number(it->rate);
        text += u"  {\n"
                "    matches = [ { node.name = \""_s
            + name + u"\" } ]\n"
                     "    actions = {\n"
                     "      update-props = {\n"
                     "        audio.format = \""_s
            + it->name + u"\"\n"
                         "        audio.rate = "_s
            + rate + u'\n';
        if (!it.key().startsWith("alsa_input"_L1)) {
            // Without this, PipeWire would convert everything to its own rate first (usually 48000)
            text += u"        node.force-rate = "_s + rate + u'\n';
        }
        text += u"      }\n"
                "    }\n"
                "  }\n"_s;
    }
    return text + u"]\n"_s;
}

QString Formats::toString(const Format &format)
{
    return format.isValid() ? u"%1 %2"_s.arg(format.name).arg(format.rate) : QString();
}

Format Formats::fromString(const QString &text)
{
    const QString name = text.section(u' ', 0, 0);
    return {name, bitsOf(name), text.section(u' ', 1, 1).toInt()};
}
