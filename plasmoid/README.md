# VXE R1 Battery plasmoid

A KDE Plasma 6 system-tray widget for the VXE R1 SE battery reader. Pulls battery info via the CLI every 30 minutes and shows in systray.

## Install

First install the USB permission rule if it is not already installed:

```sh
sudo cp ../50-vxe-r1-battery.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
sudo udevadm trigger
```

Reconnect the mouse or receiver, then run:

```sh
./install.sh
```