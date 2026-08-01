import QtQuick
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasma5support as Plasma5Support
import org.kde.plasma.plasmoid

PlasmoidItem {
    id: root

    property int batteryPercent: -1
    property bool charging: false
    property int voltageMillivolts: 0
    property string connection: ""
    property bool available: false
    property bool refreshing: false
    property string errorMessage: ""
    property string activeCommand: ""
    property date lastUpdated

    readonly property bool showPercentage: plasmoid.configuration.showPercentage
    readonly property bool lowBattery: available && batteryPercent <= 20 && !charging
    readonly property string stateText: {
        if (!available) {
            return errorMessage.length > 0 ? i18n("Not available") : i18n("Waiting for data")
        }
        if (charging) {
            return batteryPercent >= 100 ? i18n("Fully charged") : i18n("Charging")
        }
        return i18n("Discharging")
    }
    readonly property string iconName: {
        if (!available) {
            return "battery-missing-symbolic"
        }
        const level = Math.max(0, Math.min(100, Math.round(batteryPercent / 10) * 10))
        const paddedLevel = ("00" + level).slice(-3)
        const chargingSuffix = charging && level < 100 ? "-charging" : ""
        return "battery-" + paddedLevel + chargingSuffix + "-symbolic"
    }
    readonly property string tooltipText: {
        if (!available) {
            return errorMessage.length > 0 ? errorMessage : i18n("Waiting for battery information")
        }
        const voltage = i18n("%1 mV", voltageMillivolts)
        return i18n("%1% — %2 — %3", batteryPercent, stateText, voltage)
    }

    Plasmoid.icon: "input-mouse-battery"
    Plasmoid.status: errorMessage.length > 0
        ? PlasmaCore.Types.NeedsAttentionStatus
        : PlasmaCore.Types.ActiveStatus
    toolTipMainText: i18n("VXE R1 SE Battery")
    toolTipSubText: tooltipText

    compactRepresentation: CompactRepresentation {
        applet: root
    }

    fullRepresentation: FullRepresentation {
        applet: root
    }

    function refresh() {
        if (refreshing) {
            return
        }

        const configuredCommand = String(plasmoid.configuration.command).trim()
        const command = configuredCommand.length > 0
            ? configuredCommand
            : "$HOME/.local/bin/vxe-r1-battery"

        activeCommand = command + " --json"
        if (executable.connectedSources.indexOf(activeCommand) !== -1) {
            executable.disconnectSource(activeCommand)
        }

        refreshing = true
        errorMessage = ""
        commandTimeout.restart()
        executable.connectSource(activeCommand)
    }

    function setError(message) {
        available = false
        batteryPercent = -1
        charging = false
        voltageMillivolts = 0
        connection = ""
        errorMessage = message.length > 0 ? message : i18n("Could not read the mouse battery")
    }

    function handleResult(data) {
        refreshing = false
        activeCommand = ""
        commandTimeout.stop()

        const stdout = data.stdout === undefined ? "" : String(data.stdout).trim()
        const stderr = data.stderr === undefined ? "" : String(data.stderr).trim()
        const exitCode = data["exit code"] === undefined ? 0 : Number(data["exit code"])

        if (exitCode !== 0) {
            setError(stderr.length > 0 ? stderr.replace(/^error:\s*/, "") : i18n("Battery reader exited with code %1", exitCode))
            return
        }

        try {
            const report = JSON.parse(stdout)
            const percent = Number(report.battery_percent)
            const millivolts = Number(report.voltage_millivolts)
            if (!Number.isFinite(percent) || percent < 0 || percent > 100 || !Number.isFinite(millivolts)) {
                throw new Error(i18n("Invalid battery values"))
            }

            batteryPercent = Math.round(percent)
            charging = report.charging === true
            voltageMillivolts = Math.round(millivolts)
            connection = report.connection ? String(report.connection) : i18n("Unknown")
            available = true
            errorMessage = ""
            lastUpdated = new Date()
        } catch (error) {
            setError(i18n("Invalid response from battery reader: %1", error.message))
        }
    }

    Plasma5Support.DataSource {
        id: executable

        engine: "executable"
        connectedSources: []

        onNewData: function(sourceName, data) {
            disconnectSource(sourceName)
            root.handleResult(data)
        }
    }

    Timer {
        id: refreshTimer

        interval: Math.max(5, Number(plasmoid.configuration.pollInterval)) * 1000
        repeat: true
        running: true
        triggeredOnStart: true
        onTriggered: root.refresh()
    }

    Timer {
        id: commandTimeout

        interval: 10000
        repeat: false
        onTriggered: {
            if (root.refreshing) {
                if (root.activeCommand.length > 0) {
                    executable.disconnectSource(root.activeCommand)
                    root.activeCommand = ""
                }
                root.refreshing = false
                root.setError(i18n("Battery reader timed out"))
            }
        }
    }
}
