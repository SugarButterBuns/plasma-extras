/*
    SPDX-License-Identifier: GPL-2.0-or-later
*/

#include "../kcm/formats.h"

#include <QTest>

using namespace Qt::StringLiterals;

class FormatsTest : public QObject
{
    Q_OBJECT

    static QStringList describe(const QList<Format> &formats)
    {
        QStringList result;
        for (const Format &format : formats) {
            result << u"%1/%2 %3"_s.arg(format.bits).arg(format.rate).arg(format.name);
        }
        return result;
    }

    const QString usbHeadset = uR"(Example Headset at usb-0000:00:14.0-5, high speed : USB Audio

Playback:
  Status: Running
    Interface = 1
    Altset = 2
    Packet Size = 582
    Momentary freq = 96000 Hz (0xc.0000)
  Interface 1
    Altset 1
    Format: S16_LE
    Channels: 2
    Endpoint: 0x01 (1 OUT) (ADAPTIVE)
    Rates: 48000, 96000
    Data packet interval: 125 us
    Bits: 16
    Channel map: FL FR
  Interface 1
    Altset 2
    Format: S24_3LE
    Channels: 2
    Endpoint: 0x01 (1 OUT) (ADAPTIVE)
    Rates: 48000, 96000
    Bits: 24
    Channel map: FL FR
  Interface 1
    Altset 3
    Format: S16_LE
    Channels: 8
    Rates: 44100
    Bits: 16

Capture:
  Status: Stop
  Interface 2
    Altset 1
    Format: S16_LE
    Channels: 1
    Rates: 8000 - 48000 (continuous)
    Bits: 16
)"_s;

private Q_SLOTS:
    void usbStream()
    {
        QCOMPARE(describe(Formats::parseUsbStream(usbHeadset, true, 2)),
                 QStringList({u"16/48000 S16LE"_s, u"16/96000 S16LE"_s, u"24/48000 S24LE"_s, u"24/96000 S24LE"_s}));
        QCOMPARE(describe(Formats::parseUsbStream(usbHeadset, false, 1)), QStringList({u"16/44100 S16LE"_s, u"16/48000 S16LE"_s}));
        // Unknown channel count: list everything
        QCOMPARE(Formats::parseUsbStream(usbHeadset, true, 0).size(), 5);
        QVERIFY(Formats::parseUsbStream(QString(), true, 2).isEmpty());
    }

    void usbStreamPadded()
    {
        // 24 bits of sound in a 32 bit format, and a format this page doesn't offer
        const QString text = u"Playback:\n  Format: S32_LE\n  Channels: 2\n  Rates: 44100\n  Bits: 24\n"
                             "  Format: SPECIAL DSD_U32_BE\n  Channels: 2\n  Rates: 352800\n  Bits: 32\n"_s;
        QCOMPARE(describe(Formats::parseUsbStream(text, true, 2)), QStringList({u"24/44100 S32LE"_s}));
    }

    void dump()
    {
        const QByteArray json = R"([
            {"type": "PipeWire:Interface:Core", "info": {"props": {}}},
            {"id": 5, "type": "PipeWire:Interface:Metadata"},
            {"info": {"props": {"media.class": "Audio/Source", "factory.name": "api.alsa.pcm.source", "node.name": "alsa_input.mic",
                                "node.description": "Mic", "alsa.card": "1", "alsa.device": "2", "audio.channels": 1},
                      "params": {"EnumFormat": [{"mediaSubtype": "raw", "format": "S16LE", "rate": 16000}]}}},
            {"info": {"props": {"media.class": "Audio/Sink", "factory.name": "api.alsa.pcm.sink", "node.name": "alsa_output.card",
                                "node.description": "A card", "alsa.card": 0, "alsa.device": 0, "audio.channels": 2},
                      "params": {"EnumFormat": [
                          {"mediaSubtype": "raw",
                           "format": {"default": "S32P", "alt1": "S32P", "alt2": "S32LE", "alt3": "S16LE", "alt4": "U8"},
                           "rate": {"default": 48000, "min": 44100, "max": 96000}},
                          {"mediaSubtype": "dsd", "rate": {"default": 384000, "min": 352800, "max": -8}}]}}},
            {"info": {"props": {"media.class": "Audio/Sink", "factory.name": "api.alsa.pcm.sink", "node.name": "alsa_output.broken"},
                      "params": {}}},
            {"info": {"props": {"media.class": "Audio/Sink", "factory.name": "api.bluez5.a2dp.sink", "node.name": "bluez_output.x"}}}
        ])";
        const QList<Device> devices = Formats::parseDump(json);
        QCOMPARE(devices.size(), 3);
        QCOMPARE(devices[0].name, u"alsa_output.card"_s);
        QCOMPARE(devices[0].card, 0);
        QCOMPARE(describe(devices[0].formats),
                 QStringList({u"16/44100 S16LE"_s, u"16/48000 S16LE"_s, u"16/88200 S16LE"_s, u"16/96000 S16LE"_s,
                              u"32/44100 S32LE"_s, u"32/48000 S32LE"_s, u"32/88200 S32LE"_s, u"32/96000 S32LE"_s}));
        QCOMPARE(devices[1].name, u"alsa_output.broken"_s);
        QCOMPARE(devices[1].description, u"alsa_output.broken"_s);
        QVERIFY(devices[1].formats.isEmpty());
        QVERIFY(!devices[2].output);
        QCOMPARE(devices[2].card, 1);
        QCOMPARE(devices[2].pcm, 2);
        QCOMPARE(describe(devices[2].formats), QStringList({u"16/16000 S16LE"_s}));

        QVERIFY(Formats::parseDump("not json").isEmpty());
        QVERIFY(Formats::parseDump({}).isEmpty());
    }

    void live()
    {
        const QString params = u"access: MMAP_INTERLEAVED\nformat: S24_3LE\nsubformat: STD\nchannels: 2\nrate: 96000 (96000/1)\nperiod_size: 512\n"_s;
        LiveStream live = Formats::parseLive(params, u"state: RUNNING\nowner_pid   : 1234\n"_s);
        QCOMPARE(describe({live.format}), QStringList({u"24/96000 S24LE"_s}));
        QCOMPARE(live.alsaName, u"S24_3LE"_s);
        QCOMPARE(live.channels, 2);
        QVERIFY(live.isOpen() && live.running);

        live = Formats::parseLive(params, u"state: PREPARED\n"_s);
        QVERIFY(live.isOpen() && !live.running);

        for (const QString &closed : {u"closed\n"_s, QString()}) {
            live = Formats::parseLive(closed, closed);
            QVERIFY(!live.isOpen() && !live.running && !live.format.isValid());
        }

        live = Formats::parseLive(u"format: DSD_U32_BE\nchannels: 2\nrate: 88200 (88200/1)\n"_s, u"state: RUNNING\n"_s);
        QVERIFY(live.running && !live.format.isValid());
        QCOMPARE(live.format.rate, 88200);
    }

    void savedFormat()
    {
        const Format format{u"S24LE"_s, 24, 96000};
        QCOMPARE(Formats::toString(format), u"S24LE 96000"_s);
        QCOMPARE(Formats::fromString(u"S24LE 96000"_s), format);
        for (const QString &bad : {u""_s, u"S24LE"_s, u"96000"_s, u"S24LE x"_s, u"\" } 96000"_s}) {
            QVERIFY2(!Formats::fromString(bad).isValid(), qPrintable(bad));
        }
    }

    void rules()
    {
        const QString rules = Formats::toRules({
            {u"alsa_input.mic"_s, {u"S16LE"_s, 16, 48000}},
            {u"alsa_output.a\"b\\c"_s, {u"S24LE"_s, 24, 96000}},
        });
        const qsizetype output = rules.indexOf(u"alsa_output"_s);
        QVERIFY(output > 0);
        // Only outputs set PipeWire's own rate
        QVERIFY(!rules.left(output).contains(u"force-rate"_s));
        QVERIFY(rules.contains(u"audio.rate = 48000"_s));
        QVERIFY(rules.mid(output).contains(u"node.force-rate = 96000"_s));
        const QString escapedName = u"\"alsa_output.a\\\"b\\\\c\""_s;
        QVERIFY(rules.contains(escapedName));
    }
};

QTEST_GUILESS_MAIN(FormatsTest)

#include "formatstest.moc"
