use std::env;
use std::fmt;
#[cfg(target_os = "linux")]
use std::fs::{self, File, OpenOptions};
#[cfg(target_os = "linux")]
use std::io::{self, Read, Write};
#[cfg(target_os = "linux")]
use std::os::fd::AsRawFd;
#[cfg(target_os = "linux")]
use std::path::Path;
use std::time::Duration;
#[cfg(target_os = "linux")]
use std::time::Instant;

use rusb::{Context, Device, DeviceDescriptor, UsbContext};
#[cfg(not(target_os = "linux"))]
use rusb::{DeviceHandle, Direction, Recipient, RequestType};

const INTERFACE: u8 = 1;
const REPORT_ID: u8 = 0x08;
const REPORT_LEN: usize = 17;
const STATUS_COMMAND: u8 = 0x03;
const POWER_COMMAND: u8 = 0x04;
const CHECKSUM_MAGIC: u8 = 0x55;
#[cfg(not(target_os = "linux"))]
const CONTROL_TIMEOUT: Duration = Duration::from_millis(250);
const READ_TIMEOUT: Duration = Duration::from_millis(500);

// usb device IDs in wired and 2.4 GHz mode.
const KNOWN_DEVICES: &[(u16, u16, &str)] = &[
    (0x3554, 0xf58f, "VXE R1 SE (wired)"),
    (0x373b, 0x1085, "VXE R1 SE (2.4 GHz)"),
];

#[derive(Debug)]
struct AppError(String);

impl AppError {
    fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for AppError {}

#[derive(Debug, Clone, Copy)]
struct Battery {
    percent: u8,
    charging: bool,
    millivolts: u16,
}

#[derive(Debug, Clone, Copy)]
struct SelectedDevice {
    vendor_id: u16,
    product_id: u16,
    label: &'static str,
}

fn checksum(data: &[u8]) -> u8 {
    debug_assert!(!data.is_empty());
    let sum = data[..data.len() - 1]
        .iter()
        .fold(0u8, |sum, byte| sum.wrapping_add(*byte));
    CHECKSUM_MAGIC.wrapping_sub(sum)
}

fn request(command: u8) -> [u8; REPORT_LEN] {
    let mut payload = [0u8; REPORT_LEN];
    payload[0] = REPORT_ID;
    payload[1] = command;
    payload[REPORT_LEN - 1] = checksum(&payload);
    payload
}

fn check_response(response: &[u8], command: u8) -> Result<(), AppError> {
    if response.len() != REPORT_LEN {
        return Err(AppError::new(format!(
            "unexpected HID response length: {} (expected {})",
            response.len(),
            REPORT_LEN
        )));
    }
    if response[0] != REPORT_ID || response[1] != command {
        return Err(AppError::new("received an unexpected HID response"));
    }
    if response[REPORT_LEN - 1] != checksum(response) {
        return Err(AppError::new("HID response has an invalid checksum"));
    }
    Ok(())
}

fn matching_device(descriptor: &DeviceDescriptor) -> Option<SelectedDevice> {
    KNOWN_DEVICES
        .iter()
        .find(|(vendor_id, product_id, _)| {
            descriptor.vendor_id() == *vendor_id && descriptor.product_id() == *product_id
        })
        .map(|(vendor_id, product_id, label)| SelectedDevice {
            vendor_id: *vendor_id,
            product_id: *product_id,
            label,
        })
}

fn find_device(context: &Context) -> Result<(Device<Context>, SelectedDevice), AppError> {
    for device in context
        .devices()
        .map_err(|error| AppError::new(format!("could not enumerate USB devices: {error}")))?
        .iter()
    {
        let descriptor = device
            .device_descriptor()
            .map_err(|error| AppError::new(format!("could not read USB descriptor: {error}")))?;
        if let Some(selected) = matching_device(&descriptor) {
            return Ok((device, selected));
        }
    }

    Err(AppError::new(
        "VXE R1 SE not found; connect the mouse by USB or plug in its 2.4 GHz receiver",
    ))
}

#[cfg(target_os = "linux")]
fn ancestor_attribute(path: &Path, name: &str) -> Option<String> {
    path.ancestors().find_map(|ancestor| {
        fs::read_to_string(ancestor.join(name))
            .ok()
            .map(|value| value.trim().to_owned())
    })
}

#[cfg(target_os = "linux")]
fn open_device(device: &Device<Context>) -> Result<File, AppError> {
    let descriptor = device
        .device_descriptor()
        .map_err(|error| AppError::new(format!("could not read USB descriptor: {error}")))?;
    let hidraw_entries = fs::read_dir("/sys/class/hidraw")
        .map_err(|error| AppError::new(format!("could not enumerate hidraw devices: {error}")))?;

    for entry in hidraw_entries.flatten() {
        let Ok(sysfs_device) = fs::canonicalize(entry.path().join("device")) else {
            continue;
        };
        let Some(interface) = ancestor_attribute(&sysfs_device, "bInterfaceNumber")
            .and_then(|value| u8::from_str_radix(&value, 16).ok())
        else {
            continue;
        };
        let Some(vendor_id) = ancestor_attribute(&sysfs_device, "idVendor")
            .and_then(|value| u16::from_str_radix(&value, 16).ok())
        else {
            continue;
        };
        let Some(product_id) = ancestor_attribute(&sysfs_device, "idProduct")
            .and_then(|value| u16::from_str_radix(&value, 16).ok())
        else {
            continue;
        };
        let Some(bus_number) =
            ancestor_attribute(&sysfs_device, "busnum").and_then(|value| value.parse::<u8>().ok())
        else {
            continue;
        };
        let Some(device_address) =
            ancestor_attribute(&sysfs_device, "devnum").and_then(|value| value.parse::<u8>().ok())
        else {
            continue;
        };

        if interface != INTERFACE
            || vendor_id != descriptor.vendor_id()
            || product_id != descriptor.product_id()
            || bus_number != device.bus_number()
            || device_address != device.address()
        {
            continue;
        }

        let path = Path::new("/dev").join(entry.file_name());
        return OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)
            .map_err(|error| {
                AppError::new(format!(
                    "could not open {}: {error} (install the udev rule and reconnect the device)",
                    path.display()
                ))
            });
    }

    Err(AppError::new(
        "VXE R1 SE hidraw interface was not found; reconnect the mouse or receiver",
    ))
}

#[cfg(not(target_os = "linux"))]
fn endpoint_address(device: &Device<Context>) -> Result<u8, AppError> {
    let descriptor = device
        .active_config_descriptor()
        .map_err(|error| AppError::new(format!("could not read USB configuration: {error}")))?;

    descriptor
        .interfaces()
        .find(|interface| interface.number() == INTERFACE)
        .and_then(|interface| {
            interface
                .descriptors()
                .flat_map(|interface| interface.endpoint_descriptors())
                .find(|endpoint| {
                    endpoint.direction() == Direction::In
                        && endpoint.transfer_type() == rusb::TransferType::Interrupt
                })
        })
        .map(|endpoint| endpoint.address())
        .ok_or_else(|| AppError::new("VXE R1 SE HID input endpoint was not found"))
}

#[cfg(not(target_os = "linux"))]
fn open_device(device: &Device<Context>) -> Result<(DeviceHandle<Context>, u8), AppError> {
    let endpoint = endpoint_address(device)?;
    let handle = device
        .open()
        .map_err(|error| AppError::new(format!("could not open VXE R1 SE: {error}")))?;

    handle
        .set_auto_detach_kernel_driver(true)
        .map_err(|error| AppError::new(format!("could not prepare USB interface: {error}")))?;
    handle.claim_interface(INTERFACE).map_err(|error| {
        AppError::new(format!(
            "could not claim the VXE R1 SE HID interface: {error} (check USB permissions)"
        ))
    })?;

    Ok((handle, endpoint))
}

#[cfg(not(target_os = "linux"))]
fn send_command(
    handle: &mut DeviceHandle<Context>,
    payload: &[u8; REPORT_LEN],
) -> Result<(), AppError> {
    let request_type = rusb::request_type(Direction::Out, RequestType::Class, Recipient::Interface);
    let written = handle
        .write_control(
            request_type,
            0x09,                                          // HID_SET_REPORT
            u16::from(0x02u8) << 8 | u16::from(REPORT_ID), // output report + ID
            u16::from(INTERFACE),
            payload,
            CONTROL_TIMEOUT,
        )
        .map_err(|error| AppError::new(format!("could not send HID command: {error}")))?;
    if written != payload.len() {
        return Err(AppError::new("USB sent an incomplete HID command"));
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn send_command(handle: &mut File, payload: &[u8; REPORT_LEN]) -> Result<(), AppError> {
    let written = handle
        .write(payload)
        .map_err(|error| AppError::new(format!("could not send HID command: {error}")))?;
    if written != payload.len() {
        return Err(AppError::new("hidraw sent an incomplete HID command"));
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn wait_until_readable(handle: &File, deadline: Instant) -> Result<bool, AppError> {
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Ok(false);
        }
        let timeout_ms = remaining.as_millis().clamp(1, i32::MAX as u128) as i32;
        let mut descriptor = libc::pollfd {
            fd: handle.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };

        // SAFETY: descriptor points to one initialized pollfd for the duration of this call.
        let result = unsafe { libc::poll(&mut descriptor, 1, timeout_ms) };
        if result < 0 {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(AppError::new(format!(
                "could not wait for HID response: {error}"
            )));
        }
        if result == 0 {
            return Ok(false);
        }
        if descriptor.revents & libc::POLLIN != 0 {
            return Ok(true);
        }
        if descriptor.revents & (libc::POLLERR | libc::POLLHUP | libc::POLLNVAL) != 0 {
            return Err(AppError::new("the VXE R1 SE hidraw device disconnected"));
        }
    }
}

#[cfg(target_os = "linux")]
fn receive_response(handle: &mut File, command: u8) -> Result<[u8; REPORT_LEN], AppError> {
    let deadline = Instant::now() + READ_TIMEOUT;
    loop {
        if !wait_until_readable(handle, deadline)? {
            break;
        }

        let mut response = [0u8; REPORT_LEN];
        let read = match handle.read(&mut response) {
            Ok(read) => read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => {
                return Err(AppError::new(format!(
                    "could not read HID response: {error}"
                )))
            }
        };
        if read != REPORT_LEN || response[0] != REPORT_ID || response[1] != command {
            continue;
        }
        check_response(&response, command)?;
        return Ok(response);
    }

    Err(AppError::new(
        "timed out waiting for the VXE R1 SE response",
    ))
}

#[cfg(not(target_os = "linux"))]
fn receive_response(
    handle: &mut DeviceHandle<Context>,
    endpoint: u8,
    command: u8,
) -> Result<[u8; REPORT_LEN], AppError> {
    let mut response = [0u8; REPORT_LEN];
    for _ in 0..4 {
        let read = handle
            .read_interrupt(endpoint, &mut response, READ_TIMEOUT)
            .map_err(|error| AppError::new(format!("could not read HID response: {error}")))?;
        if read != REPORT_LEN || response[0] != REPORT_ID || response[1] != command {
            continue;
        }
        check_response(&response, command)?;
        return Ok(response);
    }
    Err(AppError::new(
        "timed out waiting for the VXE R1 SE response",
    ))
}

#[cfg(target_os = "linux")]
fn read_battery(handle: &mut File) -> Result<Battery, AppError> {
    let status = request(STATUS_COMMAND);
    send_command(handle, &status)?;
    let status_response = receive_response(handle, STATUS_COMMAND)?;
    if status_response[6] == 0 {
        return Err(AppError::new(
            "the VXE R1 SE is not currently available through this connection",
        ));
    }

    let power = request(POWER_COMMAND);
    send_command(handle, &power)?;
    let power_response = receive_response(handle, POWER_COMMAND)?;
    battery_from_power_response(&power_response)
}

fn battery_from_power_response(power_response: &[u8; REPORT_LEN]) -> Result<Battery, AppError> {
    if power_response[6] > 100 || power_response[7] > 1 {
        return Err(AppError::new(
            "VXE R1 SE returned an invalid battery report",
        ));
    }

    Ok(Battery {
        percent: power_response[6],
        charging: power_response[7] == 1 && power_response[6] < 100,
        millivolts: u16::from_be_bytes([power_response[8], power_response[9]]),
    })
}

#[cfg(not(target_os = "linux"))]
fn read_battery(handle: &mut DeviceHandle<Context>, endpoint: u8) -> Result<Battery, AppError> {
    let status = request(STATUS_COMMAND);
    send_command(handle, &status)?;
    let status_response = receive_response(handle, endpoint, STATUS_COMMAND)?;
    if status_response[6] == 0 {
        return Err(AppError::new(
            "the VXE R1 SE is not currently available through this connection",
        ));
    }

    let power = request(POWER_COMMAND);
    send_command(handle, &power)?;
    let power_response = receive_response(handle, endpoint, POWER_COMMAND)?;
    battery_from_power_response(&power_response)
}

fn print_help() {
    println!(
        "vxe-r1-battery {}\n\nRead the battery charge of a VXE R1 SE mouse.\n\nUSAGE:\n    vxe-r1-battery [OPTIONS]\n\nOPTIONS:\n    -j, --json    Print machine-readable JSON\n    -l, --list    List matching USB devices without reading battery state\n    -h, --help    Print this help message\n    -V, --version Print version",
        env!("CARGO_PKG_VERSION")
    );
}

fn list_devices(context: &Context) -> Result<(), AppError> {
    let mut found = false;
    for device in context
        .devices()
        .map_err(|error| AppError::new(format!("could not enumerate USB devices: {error}")))?
        .iter()
    {
        let descriptor = device
            .device_descriptor()
            .map_err(|error| AppError::new(format!("could not read USB descriptor: {error}")))?;
        if let Some(selected) = matching_device(&descriptor) {
            found = true;
            println!(
                "{:04x}:{:04x} {} (bus {}, address {})",
                selected.vendor_id,
                selected.product_id,
                selected.label,
                device.bus_number(),
                device.address()
            );
        }
    }
    if !found {
        println!("No supported VXE R1 SE USB device found.");
    }
    Ok(())
}

fn print_battery(battery: Battery, selected: SelectedDevice, json: bool) {
    if json {
        println!(
            "{{\"device\":\"VXE R1 SE\",\"connection\":\"{}\",\"vendor_id\":\"{:04x}\",\"product_id\":\"{:04x}\",\"battery_percent\":{},\"charging\":{},\"voltage_millivolts\":{}}}",
            selected.label.strip_prefix("VXE R1 SE (").and_then(|label| label.strip_suffix(')')).unwrap_or("unknown"),
            selected.vendor_id,
            selected.product_id,
            battery.percent,
            battery.charging,
            battery.millivolts
        );
    } else {
        let state = if battery.charging {
            "charging"
        } else {
            "discharging"
        };
        println!(
            "{}: {}% ({}, {} mV)",
            selected.label, battery.percent, state, battery.millivolts
        );
    }
}

fn run() -> Result<(), AppError> {
    let mut json = false;
    let mut list = false;
    for argument in env::args().skip(1) {
        match argument.as_str() {
            "-j" | "--json" => json = true,
            "-l" | "--list" => list = true,
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            "-V" | "--version" => {
                println!("{}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            value if value.starts_with('-') => {
                return Err(AppError::new(format!("unknown option: {value}")));
            }
            value => return Err(AppError::new(format!("unexpected argument: {value}"))),
        }
    }

    let context = Context::new()
        .map_err(|error| AppError::new(format!("could not initialize USB access: {error}")))?;
    if list {
        return list_devices(&context);
    }

    let (device, selected) = find_device(&context)?;
    #[cfg(target_os = "linux")]
    let battery = {
        let mut handle = open_device(&device)?;
        read_battery(&mut handle)?
    };
    #[cfg(not(target_os = "linux"))]
    let battery = {
        let (mut handle, endpoint) = open_device(&device)?;
        read_battery(&mut handle, endpoint)?
    };
    print_battery(battery, selected, json);
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_request_has_expected_shape() {
        let payload = request(POWER_COMMAND);
        assert_eq!(payload[0], REPORT_ID);
        assert_eq!(payload[1], POWER_COMMAND);
        assert_eq!(
            payload,
            [8, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 73]
        );
    }

    #[test]
    fn valid_power_response_is_accepted() {
        let mut response = [0u8; REPORT_LEN];
        response[0] = REPORT_ID;
        response[1] = POWER_COMMAND;
        response[6] = 72;
        response[7] = 1;
        response[8] = 0x0f;
        response[9] = 0x23;
        response[REPORT_LEN - 1] = checksum(&response);
        check_response(&response, POWER_COMMAND).unwrap();
    }

    #[test]
    fn bad_checksum_is_rejected() {
        let mut response = [0u8; REPORT_LEN];
        response[0] = REPORT_ID;
        response[1] = POWER_COMMAND;
        response[REPORT_LEN - 1] = 0;
        assert!(check_response(&response, POWER_COMMAND).is_err());
    }
}
