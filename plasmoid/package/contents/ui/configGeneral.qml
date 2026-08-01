import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

Kirigami.FormLayout {
    id: root

    property alias cfg_command: commandField.text
    property alias cfg_pollInterval: intervalField.value
    property alias cfg_showPercentage: percentageField.checked

    QQC2.TextField {
        id: commandField

        Kirigami.FormData.label: i18n("Command:")
        Layout.fillWidth: true
        placeholderText: "$HOME/.local/bin/vxe-r1-battery"
    }

    QQC2.SpinBox {
        id: intervalField

        Kirigami.FormData.label: i18n("Refresh interval:")
        from: 5
        to: 3600
        editable: true
        textFromValue: function(value) {
            return i18np("%1 second", "%1 seconds", value)
        }
        valueFromText: function(text) {
            const match = text.match(/\d+/)
            return match ? Number(match[0]) : 60
        }
    }

    QQC2.CheckBox {
        id: percentageField

        Kirigami.FormData.label: i18n("Tray:")
        text: i18n("Show battery bar with percentage")
    }

    QQC2.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        text: i18n("The command must print the JSON produced by vxe-r1-battery --json. The widget appends --json automatically.")
        opacity: 0.75
    }
}
