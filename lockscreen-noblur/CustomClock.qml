/*
    Lock screen clock. Follows the locale's 12/24-hour and date formats.
    - topLeft: compact left-aligned design: big hours:minutes, smaller faded
      seconds and AM/PM, full date below. Otherwise it looks like Plasma's
      own centered clock.
    - showSeconds: adds seconds, with the locale's own separator.

    Based on Clock.qml from plasma-workspace:
    SPDX-FileCopyrightText: 2016 David Edmundson <davidedmundson@kde.org>
    SPDX-FileCopyrightText: 2025 Thomas Duckworth <tduck@filotimoproject.org>
    SPDX-License-Identifier: LGPL-2.0-or-later
*/

import QtQuick
import QtQuick.Layouts
import org.kde.plasma.components as PlasmaComponents3
import org.kde.kirigami as Kirigami

ColumnLayout {
    id: root

    property bool showSeconds: true
    property bool topLeft: false

    component ClockLabel: PlasmaComponents3.Label {
        readonly property bool software: GraphicsInfo.api === GraphicsInfo.Software
        textFormat: Text.PlainText
        style: software ? Text.Outline : Text.Normal
        styleColor: software ? Kirigami.Theme.backgroundColor : "transparent"
        renderType: Text.NativeRendering
        // Same-width digits, so the time doesn't wiggle as it changes.
        font.features: Object.assign({}, Kirigami.Theme.defaultFont.features, { "tnum": 1 })
    }

    readonly property real size: Kirigami.Theme.defaultFont.pointSize
    readonly property string format: Qt.locale().timeFormat(Locale.ShortFormat)
    readonly property string separator: (format.match(/([^A-Za-z])mm/) || ["", ":"])[1]
    readonly property bool twelveHour: /a/i.test(format.replace(/'[^']*'/g, ""))
    readonly property bool amPmFirst: twelveHour && /^\s*a/i.test(format)

    property date now: new Date()
    readonly property string amPm: !twelveHour ? "" : now.getHours() < 12 ? Qt.locale().amText : Qt.locale().pmText
    // Formatted with AM/PM still in the format (without it Qt would use 24-hour
    // hours), then the AM/PM text is removed.
    readonly property string hoursMinutes: [amPm, amPm.toUpperCase(), amPm.toLowerCase()]
        .reduce((text, marker) => marker ? text.split(marker).join("") : text,
                Qt.formatTime(now, format.replace(/[^A-Za-z]*ss/, "")))
        .trim()

    // Fires just after each new second (or minute, without seconds), so the
    // clock never lags and doesn't redraw more often than it changes.
    Timer {
        running: true
        repeat: true
        triggeredOnStart: true
        onTriggered: {
            root.now = new Date();
            interval = (root.showSeconds ? 1000 : 60000 - root.now.getSeconds() * 1000)
                       - root.now.getMilliseconds() + 20;
        }
    }

    spacing: topLeft ? 0 : Kirigami.Units.smallSpacing

    // Centered: Plasma's look.
    ClockLabel {
        visible: !root.topLeft
        text: Qt.formatTime(root.now, root.showSeconds && !root.format.includes("s")
                            ? root.format.replace("mm", "mm" + root.separator + "ss")
                            : root.format)
        font.pointSize: Math.round(root.size * 7.2)
        font.weight: Font.DemiBold
        font.wordSpacing: 3.0
        Layout.alignment: Qt.AlignHCenter
    }

    // Top left: [AM/PM] 3:45 :12 [PM]
    Row {
        visible: root.topLeft

        ClockLabel {
            visible: root.amPmFirst
            anchors.baseline: big.baseline
            rightPadding: Math.round(root.size * 0.6)
            text: root.amPm
            font.pointSize: Math.round(root.size * 1.8)
            font.weight: Font.Medium
            opacity: 0.75
        }
        ClockLabel {
            id: big
            text: root.hoursMinutes
            font.pointSize: Math.round(root.size * 5)
            font.weight: Font.DemiBold
        }
        ClockLabel {
            visible: root.showSeconds
            anchors.baseline: big.baseline
            text: root.separator + Qt.formatTime(root.now, "ss")
            font.pointSize: Math.round(root.size * 2.2)
            font.weight: Font.Medium
            opacity: 0.75
        }
        ClockLabel {
            visible: root.twelveHour && !root.amPmFirst
            anchors.baseline: big.baseline
            leftPadding: Math.round(root.size * 0.6)
            text: root.amPm
            font.pointSize: Math.round(root.size * 1.8)
            font.weight: Font.Medium
            opacity: 0.75
        }
    }

    ClockLabel {
        text: Qt.formatDate(root.now, Qt.locale().dateFormat(Locale.LongFormat))
        font.pointSize: Math.round(root.size * (root.topLeft ? 1.7 : 2.4))
        font.weight: root.topLeft ? Font.Medium : Font.Normal
        Layout.alignment: root.topLeft ? Qt.AlignLeft : Qt.AlignHCenter
        Layout.leftMargin: root.topLeft ? Math.round(root.size * 0.3) : 0
    }
}
