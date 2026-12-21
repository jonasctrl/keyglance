//! ZSA keyboards with firmware from Oryx, read over raw HID.

use std::error::Error;
use std::sync::mpsc::{SendError, Sender};
use std::thread;
use std::time::Duration;

use hidapi::{DeviceInfo, HidApi, HidDevice, HidResult};
use keyglance_core::zsa::{self, Command, Message};
use keyglance_core::{KeyboardLayout, oryx};
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use crate::{Event, KeyboardDriver, Status};

const VENDOR_ID: u16 = 0x3297;
const USAGE_PAGE: u16 = 0xFF60;
const POLL_INTERVAL: Duration = Duration::from_secs(1);
const ORYX_TIMEOUT: Duration = Duration::from_secs(15);

/// How hidapi reports that the user may not open the device. On macOS this is kIOReturnNotPermitted, which opening
/// returns without Input Monitoring. On Linux it is the strerror text of EACCES, which opening a hidraw node returns
/// without a udev rule. Windows asks for no permission.
const NOT_PERMITTED: Option<&str> = if cfg!(target_os = "macos") {
    Some("(0xE00002E2)")
} else if cfg!(target_os = "linux") {
    Some("Permission denied")
} else {
    None
};

pub struct ZsaDriver;

impl KeyboardDriver for ZsaDriver {
    fn run(self: Box<Self>, events: Sender<Event>) {
        if events.send(Event::Status(Status::Disconnected)).is_err() {
            return;
        }
        let mut api = match HidApi::new() {
            Ok(api) => api,
            Err(error) => {
                log::error!("Starting hidapi failed: {error}");
                return;
            }
        };
        // hidapi has no hotplug events, so the driver polls. It reports each open failure once.
        let mut failure = None;
        loop {
            match open(&mut api) {
                Ok(Some((info, device))) => {
                    failure = None;
                    log::info!("Keyboard found, starting the handshake");
                    if listen(&device, &info, &events).is_err() {
                        return;
                    }
                }
                Ok(None) => {
                    if failure.take().is_some() && events.send(Event::Status(Status::Disconnected)).is_err() {
                        return;
                    }
                }
                Err(error) => {
                    let message = error.to_string();
                    if failure.as_ref() != Some(&message) {
                        log::warn!("Opening the keyboard failed: {message}");
                        if NOT_PERMITTED.is_some_and(|text| message.contains(text))
                            && events.send(Event::Status(Status::NeedsPermission)).is_err()
                        {
                            return;
                        }
                    }
                    failure = Some(message);
                }
            }
            thread::sleep(POLL_INTERVAL);
        }
    }
}

fn open(api: &mut HidApi) -> HidResult<Option<(DeviceInfo, HidDevice)>> {
    api.reset_devices()?;
    api.add_devices(VENDOR_ID, 0)?;
    let Some(info) = api.device_list().find(|info| info.usage_page() == USAGE_PAGE).cloned() else {
        return Ok(None);
    };
    let device = info.open_device(api)?;
    Ok(Some((info, device)))
}

/// Handles the keyboard's reports until a read fails, which means it was removed, and then reports it disconnected.
/// Fails when the receiver hangs up.
fn listen(device: &HidDevice, info: &DeviceInfo, events: &Sender<Event>) -> Result<(), SendError<Event>> {
    send(device, &Command::get_firmware_version());
    let mut report = [0; zsa::REPORT_SIZE];
    loop {
        let count = match device.read(&mut report) {
            Ok(count) => count,
            Err(error) => {
                log::info!("Keyboard removed: {error}");
                return events.send(Event::Status(Status::Disconnected));
            }
        };
        let Some(message) = zsa::decode(&report[..count]) else { continue };
        for reply in zsa::replies(&message) {
            send(device, &reply);
        }
        match message {
            Message::FirmwareVersion { layout, revision } => {
                let name = info.product_string().unwrap_or("Keyboard").to_owned();
                events.send(Event::Status(Status::Connected { name }))?;
                let Some(geometry) = geometry(info.product_id()) else {
                    log::info!(
                        "No bundled layout for product {:#06x}, so the labels stay as they are",
                        info.product_id()
                    );
                    continue;
                };
                // Oryx answers on a thread of its own, so key events keep flowing meanwhile.
                let events = events.clone();
                thread::spawn(move || match fetch_layout(&layout, &revision, geometry) {
                    Ok(layout) => {
                        let _ = events.send(Event::Layout(layout));
                    }
                    Err(error) => log::error!("Reading the layout from Oryx failed: {error}"),
                });
            }
            Message::LayerChange(layer) => events.send(Event::Layer(layer))?,
            Message::Key { position, pressed } => events.send(Event::Key { position, pressed })?,
            Message::PairingInit { .. } => {}
        }
    }
}

fn send(device: &HidDevice, command: &Command) {
    // hidapi takes the report ID as the first byte, and the keyboard numbers no reports.
    let mut report = [0; zsa::REPORT_SIZE + 1];
    report[1..].copy_from_slice(&zsa::encode(command));
    if let Err(error) = device.write(&report) {
        log::error!("Sending command {} failed: {error}", command.opcode);
    }
}

/// The Oryx geometry of each USB product ID, as zsa/zapp lists them.
fn geometry(product_id: u16) -> Option<&'static str> {
    match product_id {
        0x1969 | 0x1972 => Some("moonlander"),
        0x1977 | 0x1978 => Some("voyager"),
        _ => None,
    }
}

fn fetch_layout(layout: &str, revision: &str, geometry: &str) -> Result<KeyboardLayout, Box<dyn Error>> {
    let board = KeyboardLayout::bundled(geometry).expect("each geometry has a bundled layout");
    let agent: Agent = Agent::config_builder()
        .tls_config(
            TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build(),
        )
        .timeout_global(Some(ORYX_TIMEOUT))
        .build()
        .into();
    let body = agent
        .post(oryx::ENDPOINT)
        .content_type("application/json")
        .send(oryx::request(layout, revision, geometry))?
        .body_mut()
        .read_to_string()?;
    Ok(oryx::layout(&body, &board)?)
}
