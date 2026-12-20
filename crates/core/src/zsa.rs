//! The ZSA raw HID protocol, as documented in zapp-hid-proto of github.com/zsa/zapp.

use crate::layout::KeyPosition;

pub const REPORT_SIZE: usize = 32;

const STOP_BIT: u8 = 0xFE;

const EVENT_FIRMWARE_VERSION: u8 = 0x00;
const EVENT_PAIRING_INIT: u8 = 0x01;
const EVENT_LAYER_CHANGE: u8 = 0x05;
const EVENT_KEY_PRESSED: u8 = 0x06;
const EVENT_KEY_RELEASED: u8 = 0x07;

const COMMAND_GET_FIRMWARE_VERSION: u8 = 0x00;
const COMMAND_INIT_PAIRING: u8 = 0x01;
const COMMAND_VALIDATE_PAIRING: u8 = 0x02;
const COMMAND_GET_PROTOCOL_VERSION: u8 = 0xFE;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    FirmwareVersion { layout: String, revision: String },
    PairingInit { key: Vec<u8> },
    LayerChange(u8),
    Key { position: KeyPosition, pressed: bool },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub opcode: u8,
    pub params: Vec<u8>,
}

impl Command {
    /// The first command the host sends. The reply starts the handshake.
    pub fn get_firmware_version() -> Self {
        Self { opcode: COMMAND_GET_FIRMWARE_VERSION, params: Vec::new() }
    }
}

pub fn decode(report: &[u8]) -> Option<Message> {
    let (&opcode, rest) = report.split_first()?;
    let params = rest.iter().position(|&byte| byte == STOP_BIT).map_or(rest, |end| &rest[..end]);

    match opcode {
        EVENT_FIRMWARE_VERSION => {
            // Only firmware from Oryx reports "layout/revision", and only it sends key events.
            let text = String::from_utf8_lossy(params);
            let parts: Vec<&str> = text.split('/').filter(|part| !part.is_empty()).collect();
            match parts[..] {
                [layout, revision] => {
                    Some(Message::FirmwareVersion { layout: layout.to_owned(), revision: revision.to_owned() })
                }
                _ => None,
            }
        }
        EVENT_PAIRING_INIT => params.get(..6).map(|key| Message::PairingInit { key: key.to_vec() }),
        EVENT_LAYER_CHANGE => params.first().map(|&layer| Message::LayerChange(layer)),
        EVENT_KEY_PRESSED | EVENT_KEY_RELEASED => match params {
            // The keyboard sends the column first and then the row.
            [col, row, ..] => Some(Message::Key {
                position: KeyPosition { row: *row, col: *col },
                pressed: opcode == EVENT_KEY_PRESSED,
            }),
            _ => None,
        },
        _ => None,
    }
}

/// The host pairs with a zero key, and the keyboard sends key events only once pairing has finished.
pub fn replies(message: &Message) -> Vec<Command> {
    match message {
        Message::FirmwareVersion { .. } => vec![
            Command { opcode: COMMAND_INIT_PAIRING, params: vec![0; 6] },
            Command { opcode: COMMAND_GET_PROTOCOL_VERSION, params: Vec::new() },
        ],
        Message::PairingInit { key } => vec![Command { opcode: COMMAND_VALIDATE_PAIRING, params: key.clone() }],
        _ => Vec::new(),
    }
}

pub fn encode(command: &Command) -> [u8; REPORT_SIZE] {
    let mut report = [0; REPORT_SIZE];
    report[0] = command.opcode;
    let count = command.params.len().min(REPORT_SIZE - 1);
    report[1..=count].copy_from_slice(&command.params[..count]);
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(bytes: &[u8]) -> [u8; REPORT_SIZE] {
        let mut report = [0; REPORT_SIZE];
        report[..bytes.len()].copy_from_slice(bytes);
        report
    }

    fn key(row: u8, col: u8, pressed: bool) -> Message {
        Message::Key { position: KeyPosition { row, col }, pressed }
    }

    #[test]
    fn decodes_key_press_with_column_before_row() {
        assert_eq!(decode(&report(&[0x06, 3, 1, 0xFE])), Some(key(1, 3, true)));
    }

    #[test]
    fn decodes_key_release() {
        assert_eq!(decode(&report(&[0x07, 0, 11, 0xFE])), Some(key(11, 0, false)));
    }

    #[test]
    fn decodes_layer_change() {
        assert_eq!(decode(&report(&[0x05, 2, 0xFE])), Some(Message::LayerChange(2)));
    }

    #[test]
    fn stops_params_at_the_stop_bit() {
        let bytes = [&[0x00], "abc/def".as_bytes(), &[0xFE, 0x41]].concat();
        assert_eq!(
            decode(&report(&bytes)),
            Some(Message::FirmwareVersion { layout: "abc".into(), revision: "def".into() })
        );
    }

    #[test]
    fn ignores_firmware_not_built_by_oryx() {
        let bytes = [&[0x00], "1.0.0".as_bytes(), &[0xFE]].concat();
        assert_eq!(decode(&report(&bytes)), None);
    }

    #[test]
    fn ignores_protocol_version_announcement() {
        assert_eq!(decode(&report(&[0xFE, 4])), None);
    }

    #[test]
    fn ignores_unknown_opcode_and_short_key_event() {
        assert_eq!(decode(&report(&[0x42, 1, 2, 0xFE])), None);
        assert_eq!(decode(&report(&[0x06, 3, 0xFE])), None);
    }

    #[test]
    fn firmware_version_starts_pairing() {
        let replies = replies(&Message::FirmwareVersion { layout: "abc".into(), revision: "def".into() });
        assert_eq!(replies.iter().map(|reply| reply.opcode).collect::<Vec<_>>(), [0x01, 0xFE]);
        assert_eq!(replies[0].params, [0; 6]);
    }

    #[test]
    fn pairing_init_echoes_the_key() {
        let key = vec![1, 2, 3, 4, 5, 6];
        assert_eq!(replies(&Message::PairingInit { key: key.clone() }), [Command { opcode: 0x02, params: key }]);
    }

    #[test]
    fn encode_pads_to_the_report_size() {
        let encoded = encode(&Command { opcode: 0x02, params: vec![9, 8] });
        assert_eq!(encoded.len(), REPORT_SIZE);
        assert_eq!(encoded[..3], [0x02, 9, 8]);
    }
}
