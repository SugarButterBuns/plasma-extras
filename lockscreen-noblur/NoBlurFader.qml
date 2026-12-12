/*
    Plasma's lock screen WallpaperFader without the blur and dimming: the
    password box, clock and footer fade exactly as before, and the wallpaper
    is left alone.

    Based on WallpaperFader.qml from plasma-workspace:
    SPDX-FileCopyrightText: 2014 Aleix Pol Gonzalez <aleixpol@blue-systems.com>
    SPDX-License-Identifier: GPL-2.0-or-later
*/

import QtQuick
import org.kde.kirigami as Kirigami

Item {
    id: fader

    property Item clock
    property Item mainStack
    property Item footer
    property bool alwaysShowClock: false
    // The lock screen passes its wallpaper here for Plasma's fader to draw a
    // blurred copy over it. With no blur there's nothing to draw: the wallpaper
    // itself already shows underneath. (Drawing a copy here made it black.)
    property Item source

    states: [
        State {
            name: "on"
            PropertyChanges {
                mainStack.opacity: 1
                clock.opacity: 1
                clock.shadow.opacity: 0
            }
            PropertyChanges { target: footer; opacity: 1 }
        },
        State {
            name: "off"
            PropertyChanges {
                mainStack.opacity: 0
                clock.opacity: fader.alwaysShowClock ? 1 : 0
                clock.shadow.opacity: fader.alwaysShowClock ? 1 : 0
            }
            PropertyChanges { target: footer; opacity: 0 }
        }
    ]

    transitions: Transition {
        from: "off"
        to: "on"
        reversible: true
        NumberAnimation {
            targets: [fader.mainStack, fader.footer, fader.clock]
            property: "opacity"
            duration: Kirigami.Units.veryLongDuration
            easing.type: Easing.InOutQuad
        }
    }
}
