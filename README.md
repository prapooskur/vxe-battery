# vxe-r1-battery

A small Rust CLI that reads the battery percentage, charging state, and voltage from a VXE R1 SE over USB or 2.4Ghz dongle.

## Build and run

```sh
cargo build --release
./target/release/vxe-r1-battery
./target/release/vxe-r1-battery --json
./target/release/vxe-r1-battery --list
```

If the command reports a permissions error, install `50-vxe-r1-battery.rules` into `/etc/udev/rules.d/`, reload udev, and reconnect the device:

```sh
sudo cp 50-vxe-r1-battery.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
sudo udevadm trigger
```

Based on the reverse-engineered Pulsar/VXE HID battery protocol.