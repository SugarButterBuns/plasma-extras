/*
    SPDX-License-Identifier: GPL-2.0-or-later

    Reads which audio formats each sound device supports, and writes the chosen
    ones as WirePlumber rules. Nothing in here changes anything by itself.
*/

#pragma once

#include <QByteArray>
#include <QList>
#include <QMap>
#include <QString>

// One bit depth and sample rate, with PipeWire's name for the format, such as "S24LE"
struct Format {
    QString name;
    int bits = 0;
    int rate = 0;

    bool isValid() const
    {
        return bits > 0 && rate > 0;
    }
    // Ignores the bit depth, which the name can't always tell: some 32 bit formats carry 24 bits
    bool operator==(const Format &other) const
    {
        return name == other.name && rate == other.rate;
    }
};

// What the sound driver is doing with a device right now
struct LiveStream {
    Format format; // Not valid for formats this page doesn't offer, such as DSD
    QString alsaName; // The driver's own name for the format; empty when the device is closed
    int channels = 0;
    bool running = false;

    bool isOpen() const
    {
        return !alsaName.isEmpty();
    }
    bool operator==(const LiveStream &other) const = default;
};

struct Device {
    QString name; // PipeWire's node.name, which stays the same after a restart
    QString description;
    bool output = true;
    int card = -1;
    int pcm = 0;
    int channels = 0;
    QList<Format> formats;
};

namespace Formats
{
// Bit depth of a PipeWire format name, or 0 for formats this page doesn't offer
int bitsOf(const QString &name);

// The sound devices in pw-dump's output. A device that can't be opened has no formats.
QList<Device> parseDump(const QByteArray &json);

// The formats in a USB device's /proc/asound/card*/stream* file. Unlike pw-dump, it lists
// the exact combinations, and still lists them all while one is forced.
QList<Format> parseUsbStream(const QString &text, bool output, int channels);

// From a device's hw_params and status files in /proc/asound/card*/pcm*/sub*
LiveStream parseLive(const QString &hwParams, const QString &status);

// WirePlumber config that opens each device (by name) in its format
QString toRules(const QMap<QString, Format> &choices);

// For saving: "S24LE 96000"
QString toString(const Format &format);
Format fromString(const QString &text);
}
