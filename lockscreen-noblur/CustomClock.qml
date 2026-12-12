/*
    Lock screen clock: Plasma's clock, plus optional seconds and a top-left
    layout. Follows the locale's time and date formats.
    - topLeft: a smaller, left-aligned clock for the top-left corner.
      Otherwise it looks like Plasma's own centered clock.
    - showSeconds: adds seconds, with the locale's own separator.

    Based on Clock.qml from plasma-workspace:
    SPDX-FileCopyrightText: 2016 David Edmundson <davidedmundson@kde.org>
    SPDX-FileCopyrightText: 2025 Thomas Duckworth <tduck@filotimoproject.org>
    SPDX-License-Identifier: LGPL-2.0-or-later
*/

import QtQuick
import QtQuick.Layouts
import org.kde.plasma.clock as PlasmaClock
import org.kde.plasma.components as PlasmaComponents3
import org.kde.kirigami as Kirigami

ColumnLayout {
    id: root

    property bool showSeconds: true
    property bool topLeft: false

    readonly property real size: Kirigami.Theme.defaultFont.pointSize
    readonly property string format: Qt.locale().timeFormat(Locale.ShortFormat)

    component ClockLabel: PlasmaComponents3.Label {
        readonly property bool software: GraphicsInfo.api === GraphicsInfo.Software
        textFormat: Text.PlainText
        style: software ? Text.Outline : Text.Normal
        styleColor: software ? Kirigami.Theme.backgroundColor : "transparent"
        renderType: Text.NativeRendering
        // Same-width digits, so the time doesn't wiggle as it changes.
        font.features: Object.assign({}, Kirigami.Theme.defaultFont.features, { "tnum": 1 })
    }

    // Updates exactly on each second (or minute, without seconds), and follows
    // clock and time zone changes, including after waking from sleep.
    PlasmaClock.Clock {
        id: timeSource
        trackSeconds: root.showSeconds
    }

    spacing: topLeft ? 0 : Kirigami.Units.smallSpacing

    ClockLabel {
        // Seconds go after the minutes, with the locale's own separator.
        text: Qt.formatTime(timeSource.dateTime, root.showSeconds && !root.format.includes("s")
                            ? root.format.replace("mm", "mm" + (root.format.match(/([:.])mm/) || ["", ":"])[1] + "ss")
                            : root.format)
        font.pointSize: Math.round(root.size * (root.topLeft ? 5 : 7.2))
        font.weight: Font.DemiBold
        font.wordSpacing: 3.0
        Layout.alignment: root.topLeft ? Qt.AlignLeft : Qt.AlignHCenter
    }

    ClockLabel {
        text: Qt.formatDate(timeSource.dateTime, Qt.locale().dateFormat(Locale.LongFormat))
        font.pointSize: Math.round(root.size * (root.topLeft ? 1.7 : 2.4))
        font.weight: root.topLeft ? Font.Medium : Font.Normal
        Layout.alignment: root.topLeft ? Qt.AlignLeft : Qt.AlignHCenter
        // Line the date up with the time's visible edge.
        Layout.leftMargin: root.topLeft ? Math.round(root.size * 0.3) : 0
    }
}
