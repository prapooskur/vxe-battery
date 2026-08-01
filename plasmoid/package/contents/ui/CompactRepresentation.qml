import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents

Item {
    id: compact

    required property var applet

    readonly property real sidePadding: Kirigami.Units.smallSpacing

    implicitWidth: row.implicitWidth
    implicitHeight: Kirigami.Units.iconSizes.smallMedium
    Layout.minimumWidth: implicitWidth
    Layout.preferredWidth: implicitWidth
    Layout.maximumWidth: implicitWidth
    Layout.fillHeight: true

    Accessible.name: applet.tooltipText
    Accessible.role: Accessible.Button

    RowLayout {
        id: row

        anchors.centerIn: parent
        spacing: 0

        Kirigami.Icon {
            visible: !applet.showPercentage
            Layout.leftMargin: compact.sidePadding
            Layout.rightMargin: compact.sidePadding
            Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
            Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
            source: "input-mouse-battery"
        }

        Item {
            id: batteryBar

            visible: applet.showPercentage
            Layout.minimumWidth: Kirigami.Units.gridUnit * 1.6
            Layout.preferredWidth: Kirigami.Units.gridUnit * 1.6
            Layout.maximumWidth: Kirigami.Units.gridUnit * 1.6
            Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
            Layout.leftMargin: compact.sidePadding
            Layout.rightMargin: compact.sidePadding

            Rectangle {
                id: track

                anchors {
                    left: parent.left
                    right: terminal.left
                    verticalCenter: parent.verticalCenter
                }
                height: parent.height - Kirigami.Units.smallSpacing
                radius: 1
                color: "transparent"
                border.width: 1
                border.color: applet.lowBattery
                    ? Kirigami.Theme.negativeTextColor
                    : Kirigami.Theme.textColor
                opacity: 0.7
            }

            Rectangle {
                id: terminal

                anchors {
                    right: parent.right
                    verticalCenter: parent.verticalCenter
                }
                width: 2
                height: track.height * 0.45
                radius: 0
                color: applet.lowBattery
                    ? Kirigami.Theme.negativeTextColor
                    : Kirigami.Theme.textColor
                opacity: 0.7
            }

            Rectangle {
                id: chargeFill

                readonly property real availableWidth: Math.max(0, track.width - 4)
                readonly property real chargeRatio: applet.available
                    ? Math.max(0, Math.min(1, applet.batteryPercent / 100))
                    : 0

                anchors {
                    left: track.left
                    top: track.top
                    bottom: track.bottom
                    leftMargin: 2
                    topMargin: 2
                    bottomMargin: 2
                }
                width: Math.round(availableWidth * chargeRatio)
                radius: 0
                color: applet.lowBattery
                    ? Kirigami.Theme.negativeTextColor
                    : Kirigami.Theme.highlightColor
                opacity: 0.4
            }

            PlasmaComponents.Label {
                anchors {
                    fill: track
                    leftMargin: compact.sidePadding / 2
                    rightMargin: compact.sidePadding / 2
                }
                text: applet.available ? i18n("%1%", applet.batteryPercent) : "--"
                horizontalAlignment: Text.AlignHCenter
                verticalAlignment: Text.AlignVCenter
                font.pixelSize: Math.max(7, Math.floor(track.height * 0.5))
                fontSizeMode: Text.Fit
                minimumPixelSize: 7
                font.weight: Font.DemiBold
                color: applet.lowBattery
                    ? Kirigami.Theme.negativeTextColor
                    : Kirigami.Theme.textColor
            }

        }
    }

    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.LeftButton
        hoverEnabled: true
        onClicked: applet.expanded = !applet.expanded
    }
}
