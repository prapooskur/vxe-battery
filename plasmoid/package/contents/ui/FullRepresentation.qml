import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents

Item {
    id: full

    required property var applet

    implicitWidth: Kirigami.Units.gridUnit * 18
    implicitHeight: content.implicitHeight + Kirigami.Units.largeSpacing * 2
    Layout.minimumWidth: Kirigami.Units.gridUnit * 15
    Layout.minimumHeight: content.implicitHeight + Kirigami.Units.largeSpacing * 2

    ColumnLayout {
        id: content

        anchors {
            left: parent.left
            right: parent.right
            top: parent.top
            margins: Kirigami.Units.largeSpacing
        }
        spacing: Kirigami.Units.largeSpacing

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            Kirigami.Icon {
                Layout.preferredWidth: Kirigami.Units.iconSizes.huge
                Layout.preferredHeight: Kirigami.Units.iconSizes.huge
                source: applet.iconName
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0

                PlasmaComponents.Label {
                    Layout.fillWidth: true
                    text: i18n("VXE R1 SE")
                    font.weight: Font.DemiBold
                    elide: Text.ElideRight
                }

                PlasmaComponents.Label {
                    Layout.fillWidth: true
                    text: applet.available ? i18n("%1%", applet.batteryPercent) : i18n("Unavailable")
                    font.pointSize: Kirigami.Theme.defaultFont.pointSize * 1.8
                    font.weight: Font.Bold
                    color: applet.lowBattery ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.textColor
                }

                PlasmaComponents.Label {
                    Layout.fillWidth: true
                    text: applet.stateText
                    opacity: 0.75
                }
            }
        }

        PlasmaComponents.ProgressBar {
            Layout.fillWidth: true
            visible: applet.available
            from: 0
            to: 100
            value: applet.batteryPercent
        }

        Kirigami.Separator {
            Layout.fillWidth: true
            visible: applet.available
        }

        GridLayout {
            Layout.fillWidth: true
            visible: applet.available
            columns: 2
            columnSpacing: Kirigami.Units.largeSpacing
            rowSpacing: Kirigami.Units.smallSpacing

            PlasmaComponents.Label {
                text: i18n("Connection")
                opacity: 0.75
            }
            PlasmaComponents.Label {
                Layout.fillWidth: true
                text: applet.connection
                horizontalAlignment: Text.AlignRight
                elide: Text.ElideLeft
            }

            PlasmaComponents.Label {
                text: i18n("Voltage")
                opacity: 0.75
            }
            PlasmaComponents.Label {
                Layout.fillWidth: true
                text: i18n("%1 mV", applet.voltageMillivolts)
                horizontalAlignment: Text.AlignRight
            }

            PlasmaComponents.Label {
                text: i18n("Updated")
                opacity: 0.75
            }
            PlasmaComponents.Label {
                Layout.fillWidth: true
                text: applet.lastUpdated ? Qt.formatTime(applet.lastUpdated, "hh:mm:ss") : i18n("Never")
                horizontalAlignment: Text.AlignRight
            }
        }

        PlasmaComponents.Label {
            Layout.fillWidth: true
            visible: applet.errorMessage.length > 0
            text: applet.errorMessage
            color: Kirigami.Theme.negativeTextColor
            wrapMode: Text.Wrap
        }

        RowLayout {
            Layout.fillWidth: true

            Item {
                Layout.fillWidth: true
            }

            PlasmaComponents.Button {
                icon.name: "view-refresh"
                text: applet.refreshing ? i18n("Refreshing…") : i18n("Refresh")
                enabled: !applet.refreshing
                onClicked: applet.refresh()
            }
        }
    }
}
