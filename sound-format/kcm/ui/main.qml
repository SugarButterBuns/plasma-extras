/*
    SPDX-License-Identifier: GPL-2.0-or-later
*/

import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

import org.kde.kcmutils as KCM
import org.kde.kirigami as Kirigami

KCM.ScrollViewKCM {
    id: root

    implicitWidth: Kirigami.Units.gridUnit * 36
    implicitHeight: Kirigami.Units.gridUnit * 26

    actions: Kirigami.Action {
        text: i18nc("@action:button look for sound devices again", "Refresh")
        icon.name: "view-refresh"
        // Looking again would drop changes that aren't applied yet
        enabled: !kcm.needsSave && !kcm.busy
        onTriggered: kcm.load()
    }

    headerPaddingEnabled: false
    header: ColumnLayout {
        spacing: 0

        Kirigami.InlineMessage {
            Layout.fillWidth: true
            position: Kirigami.InlineMessage.Position.Header
            type: Kirigami.MessageType.Error
            text: kcm.error
            visible: text.length > 0
        }
        Kirigami.InlineMessage {
            Layout.fillWidth: true
            position: Kirigami.InlineMessage.Position.Header
            type: Kirigami.MessageType.Information
            text: kcm.busy ? i18n("Applying… sound will be back in a moment.") : i18n("Sound stops for a moment when you apply a change.")
            visible: kcm.busy || kcm.needsSave
        }
    }

    Timer {
        interval: 2000
        repeat: true
        running: root.visible && !kcm.busy
        onTriggered: kcm.updateStatus()
    }

    view: ListView {
        id: list

        enabled: !kcm.busy
        clip: true
        model: kcm.devices

        section.property: "output"
        section.delegate: Kirigami.ListSectionHeader {
            required property string section

            width: list.width
            text: section === "true" ? i18nc("@title:group sound devices", "Output") : i18nc("@title:group sound devices", "Input")
        }

        delegate: QQC2.ItemDelegate {
            id: delegate

            required property int index
            required property string description
            required property bool output
            required property var options
            required property int currentOption
            required property string status

            width: list.width
            hoverEnabled: false
            down: false

            contentItem: RowLayout {
                spacing: Kirigami.Units.largeSpacing

                Kirigami.Icon {
                    source: delegate.output ? "audio-speakers-symbolic" : "audio-input-microphone-symbolic"
                    implicitWidth: Kirigami.Units.iconSizes.smallMedium
                    implicitHeight: Kirigami.Units.iconSizes.smallMedium
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 0

                    QQC2.Label {
                        Layout.fillWidth: true
                        text: delegate.description
                        textFormat: Text.PlainText
                        elide: Text.ElideRight
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        text: delegate.status
                        textFormat: Text.PlainText
                        elide: Text.ElideRight
                        font: Kirigami.Theme.smallFont
                        color: Kirigami.Theme.disabledTextColor
                    }
                }
                QQC2.ComboBox {
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 11
                    Accessible.name: i18nc("@label:listbox %1 is a sound device", "Format of %1", delegate.description)
                    model: delegate.options
                    currentIndex: delegate.currentOption
                    onActivated: index => kcm.choose(delegate.index, index)

                    KCM.SettingHighlighter {
                        highlight: delegate.currentOption !== 0
                    }
                }
            }
        }

        Kirigami.PlaceholderMessage {
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: list.count === 0 && !kcm.busy
            icon.name: "audio-card"
            text: i18n("No sound devices found")
            explanation: i18n("Connect one, then click Refresh. Bluetooth devices aren't listed, because they choose their own format.")
        }
    }
}
