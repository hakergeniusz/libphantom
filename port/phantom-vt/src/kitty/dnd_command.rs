// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/kitty/dnd_command.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Mirrors upstream `src/terminal/kitty/dnd_command.zig` (OSC 72 metadata).
//! Self-contained parser: no cross-crate seam needed.

/// Decoded OSC 72 metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Metadata {
    /// Event type (`t`). `None` when the metadata had no `t` key.
    pub type_: Option<EventType>,
    /// Chunking flag (`m`): true when more chunks follow.
    pub more: bool,
    /// Multiplexer client ID (`i`).
    pub client_id: u32,
    /// Operation (`o`).
    pub operation: u32,
    /// `x`, `y`, `X`, `Y` keys.
    pub cell_x: i32,
    pub cell_y: i32,
    pub pixel_x: i32,
    pub pixel_y: i32,
}

impl Metadata {
    /// Parse raw OSC 72 metadata (the part before the first `;`).
    /// Returns `None` when malformed, matching kitty which rejects the
    /// entire command on any error.
    pub fn parse(raw: &[u8]) -> Option<Metadata> {
        let mut result = Metadata::default();
        let mut pos: usize = 0;
        // The continue expression consumes the ':' separating a field
        // from the next; the body advances past the field itself.
        while pos < raw.len() {
            // Single-character key.
            let key = raw[pos];
            pos += 1;
            match key {
                b't' | b'm' | b'i' | b'o' | b'x' | b'y' | b'X' | b'Y' => {}
                _ => return None,
            }

            // '=' separator.
            if pos >= raw.len() {
                return None;
            }
            if raw[pos] != b'=' {
                return None;
            }
            pos += 1;

            // Value.
            if pos >= raw.len() {
                return None;
            }
            match key {
                b't' => {
                    result.type_ = EventType::from_u8(raw[pos]);
                    if result.type_.is_none() {
                        return None;
                    }
                    pos += 1;
                }
                b'm' | b'i' | b'o' => {
                    let v = parse_unsigned(raw, &mut pos)?;
                    match key {
                        b'm' => result.more = v != 0,
                        b'i' => result.client_id = v,
                        b'o' => result.operation = v,
                        _ => unreachable!(),
                    }
                }
                b'x' | b'y' | b'X' | b'Y' => {
                    let negative = raw[pos] == b'-';
                    if negative {
                        pos += 1;
                    }
                    let unsigned = parse_unsigned(raw, &mut pos)?;
                    // Matches kitty's cast of the u32 magnitude to i32,
                    // which wraps rather than erroring on overflow.
                    let magnitude = unsigned as i32;
                    let v = if negative {
                        0i32.wrapping_sub(magnitude)
                    } else {
                        magnitude
                    };
                    match key {
                        b'x' => result.cell_x = v,
                        b'y' => result.cell_y = v,
                        b'X' => result.pixel_x = v,
                        b'Y' => result.pixel_y = v,
                        _ => unreachable!(),
                    }
                }
                _ => unreachable!(),
            }

            // Values are separated by ':'. The loop's continue expression
            // in upstream consumes it, so advance past it here.
            if pos >= raw.len() {
                break;
            }
            if raw[pos] != b':' {
                return None;
            }
            pos += 1;
        }

        Some(result)
    }
}

/// Parse an unsigned decimal value at `pos`, advancing it. At most
/// 10 digits and at most u32::MAX, matching kitty.
fn parse_unsigned(raw: &[u8], pos: &mut usize) -> Option<u32> {
    let start = *pos;
    let mut acc: u64 = 0;
    let mut i = start;
    while i < raw.len() && i < start + 10 {
        let d = raw[i].wrapping_sub(b'0');
        if d > 9 {
            break;
        }
        acc = acc * 10 + d as u64;
        i += 1;
    }
    if i == start {
        return None;
    }
    *pos = i;
    u32::try_from(acc).ok()
}

/// The event type, i.e. values for the `t` metadata key. A single OSC 72
/// code is used for both directions of the protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum EventType {
    Register = b'a',
    Unregister = b'A',
    Status = b'm',
    Drop = b'M',
    Request = b'r',
    RequestError = b'R',
    Offer = b'o',
    Present = b'p',
    StartDrag = b'P',
    DragEvent = b'e',
    DragError = b'E',
    RemoteData = b'k',
    Query = b'q',
}

impl EventType {
    fn from_u8(value: u8) -> Option<EventType> {
        Some(match value {
            b'a' => EventType::Register,
            b'A' => EventType::Unregister,
            b'm' => EventType::Status,
            b'M' => EventType::Drop,
            b'r' => EventType::Request,
            b'R' => EventType::RequestError,
            b'o' => EventType::Offer,
            b'p' => EventType::Present,
            b'P' => EventType::StartDrag,
            b'e' => EventType::DragEvent,
            b'E' => EventType::DragError,
            b'k' => EventType::RemoteData,
            b'q' => EventType::Query,
            _ => return None,
        })
    }
}

/// A drop operation. Values match the protocol's `o` key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    None,
    Copy,
    Move,
}

impl Operation {
    /// Convert a protocol `o` value the way kitty does: anything other
    /// than copy or move means none.
    pub fn from_protocol(v: u32) -> Operation {
        match v {
            1 => Operation::Copy,
            2 => Operation::Move,
            _ => Operation::None,
        }
    }
}

/// The set of operations allowed by a drag source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Operations {
    pub copy: bool,
    pub move_: bool,
}

impl Operations {
    pub fn protocol_value(self) -> u8 {
        (self.copy as u8) | ((self.move_ as u8) << 1)
    }
}

/// A decoded `t=r` data request. The request form is disambiguated by
/// which keys are non-zero, mirroring kitty's drop_process_queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    /// x=y=Y=0: the drop is concluded with the given operation.
    Conclude(Operation),
    /// Y=0, y=0, x!=0: request data for the 1-based MIME index x.
    Mime(i32),
    /// Y=0, y!=0: request the contents of the y'th (1-based) file.
    Uri { mime_idx: i32, uri_idx: i32 },
    /// Y!=0: request entry x (1-based) of directory handle Y.
    Dir { handle: i32, entry: i32 },
}

impl Request {
    pub fn init(meta: Metadata) -> Request {
        if meta.pixel_y != 0 {
            return Request::Dir {
                handle: meta.pixel_y,
                entry: meta.cell_x,
            };
        }
        if meta.cell_y != 0 {
            return Request::Uri {
                mime_idx: meta.cell_x,
                uri_idx: meta.cell_y,
            };
        }
        if meta.cell_x != 0 {
            return Request::Mime(meta.cell_x);
        }
        Request::Conclude(Operation::from_protocol(meta.operation))
    }
}

/// Chunk reassembly state. While a chunked command is in progress, the
/// metadata of the first chunk is reused for all subsequent chunks; only
/// the `more` flag is taken from each continuation.
#[derive(Debug, Clone, Copy, Default)]
pub struct Chunking {
    pub active: bool,
    pub metadata: Metadata,
}

impl Chunking {
    /// Returns the effective metadata for a received chunk and updates
    /// the reassembly state.
    pub fn apply(&mut self, meta: Metadata) -> Metadata {
        if self.active {
            let mut copy = self.metadata;
            copy.more = meta.more;
            self.active = meta.more;
            return copy;
        }

        if meta.more {
            self.active = true;
            self.metadata = meta;
        }

        meta
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "Metadata: empty"
    #[test]
    fn metadata_empty() {
        let meta = Metadata::parse(b"").unwrap();
        assert_eq!(None, meta.type_);
        assert!(!meta.more);
        assert_eq!(0, meta.client_id);
    }

    // upstream test: "Metadata: all keys"
    #[test]
    fn metadata_all_keys() {
        let meta = Metadata::parse(b"t=m:m=1:i=3:o=2:x=10:y=5:X=320:Y=200").unwrap();
        assert_eq!(Some(EventType::Status), meta.type_);
        assert!(meta.more);
        assert_eq!(3, meta.client_id);
        assert_eq!(2, meta.operation);
        assert_eq!(10, meta.cell_x);
        assert_eq!(5, meta.cell_y);
        assert_eq!(320, meta.pixel_x);
        assert_eq!(200, meta.pixel_y);
    }

    // upstream test: "Metadata: all event types"
    #[test]
    fn metadata_all_event_types() {
        let cases = [
            (&b"t=a"[..], EventType::Register),
            (b"t=A", EventType::Unregister),
            (b"t=m", EventType::Status),
            (b"t=M", EventType::Drop),
            (b"t=r", EventType::Request),
            (b"t=R", EventType::RequestError),
            (b"t=o", EventType::Offer),
            (b"t=p", EventType::Present),
            (b"t=P", EventType::StartDrag),
            (b"t=e", EventType::DragEvent),
            (b"t=E", EventType::DragError),
            (b"t=k", EventType::RemoteData),
            (b"t=q", EventType::Query),
        ];
        for (raw, expected) in cases {
            assert_eq!(expected, Metadata::parse(raw).unwrap().type_.unwrap());
        }
    }

    // upstream test: "Metadata: case-sensitive coordinate keys"
    #[test]
    fn metadata_case_sensitive_coordinate_keys() {
        let meta = Metadata::parse(b"x=10:Y=200").unwrap();
        assert_eq!(10, meta.cell_x);
        assert_eq!(0, meta.cell_y);
        assert_eq!(0, meta.pixel_x);
        assert_eq!(200, meta.pixel_y);
    }

    // upstream test: "Metadata: negative coordinates"
    #[test]
    fn metadata_negative_coordinates() {
        let meta = Metadata::parse(b"t=m:x=-1:y=-1").unwrap();
        assert_eq!(-1, meta.cell_x);
        assert_eq!(-1, meta.cell_y);
    }

    // upstream test: "Metadata: malformed inputs rejected"
    #[test]
    fn metadata_malformed_inputs_rejected() {
        // Unknown event type.
        assert!(Metadata::parse(b"t=z").is_none());
        // Unknown key.
        assert!(Metadata::parse(b"z=1").is_none());
        // Missing '=' mid-stream.
        assert!(Metadata::parse(b"x10").is_none());
        // No digits.
        assert!(Metadata::parse(b"x=notanumber").is_none());
        assert!(Metadata::parse(b"x=-").is_none());
        // Too large.
        assert!(Metadata::parse(b"i=4294967296").is_none());
        assert!(Metadata::parse(b"i=99999999999").is_none());
        // Garbage after value.
        assert!(Metadata::parse(b"x=1z").is_none());
        // No whitespace tolerance, matching kitty.
        assert!(Metadata::parse(b"t=a: x=1").is_none());
        assert!(Metadata::parse(b"t = a").is_none());
        // Truncated mid-construct, matching kitty's final-state check.
        assert!(Metadata::parse(b"t").is_none());
        assert!(Metadata::parse(b"t=").is_none());
        assert!(Metadata::parse(b"x=").is_none());
        assert!(Metadata::parse(b"t=r:x=").is_none());
        assert!(Metadata::parse(b"x=1:t=").is_none());
    }

    // upstream test: "Metadata: trailing separator accepted"
    #[test]
    fn metadata_trailing_separator_accepted() {
        // Kitty's state machine accepts the metadata ending right after a
        // value separator.
        let meta = Metadata::parse(b"t=a:").unwrap();
        assert_eq!(EventType::Register, meta.type_.unwrap());
    }

    // upstream test: "Metadata: u32 boundary accepted"
    #[test]
    fn metadata_u32_boundary_accepted() {
        let meta = Metadata::parse(b"i=4294967295").unwrap();
        assert_eq!(u32::MAX, meta.client_id);
    }

    // upstream test: "Request: classification"
    #[test]
    fn request_classification() {
        // Conclude.
        let r = Request::init(Metadata::parse(b"t=r:o=2").unwrap());
        assert_eq!(Request::Conclude(Operation::Move), r);
        // Conclude with unknown operation is none (canceled).
        let r = Request::init(Metadata::parse(b"t=r:o=9").unwrap());
        assert_eq!(Request::Conclude(Operation::None), r);
        // MIME data request.
        let r = Request::init(Metadata::parse(b"t=r:x=2").unwrap());
        assert_eq!(Request::Mime(2), r);
        // URI file request.
        let r = Request::init(Metadata::parse(b"t=r:x=1:y=3").unwrap());
        assert_eq!(
            Request::Uri {
                mime_idx: 1,
                uri_idx: 3,
            },
            r
        );
        // Directory handle request.
        let r = Request::init(Metadata::parse(b"t=r:Y=2:x=1").unwrap());
        assert_eq!(
            Request::Dir {
                handle: 2,
                entry: 1,
            },
            r
        );
    }

    // upstream test: "Chunking: reassembly reuses first chunk metadata"
    #[test]
    fn chunking_reassembly_reuses_first_chunk_metadata() {
        let mut chunking = Chunking::default();

        // First chunk starts reassembly.
        let first = chunking.apply(Metadata::parse(b"t=m:o=1:m=1").unwrap());
        assert!(chunking.active);
        assert_eq!(Some(EventType::Status), first.type_);
        assert!(first.more);

        // Continuation metadata is ignored except for `more`.
        let second = chunking.apply(Metadata::parse(b"t=q:o=2:m=1").unwrap());
        assert!(chunking.active);
        assert_eq!(Some(EventType::Status), second.type_);
        assert_eq!(1, second.operation);
        assert!(second.more);

        // Final chunk ends reassembly.
        let last = chunking.apply(Metadata::parse(b"t=q:m=0").unwrap());
        assert!(!chunking.active);
        assert_eq!(Some(EventType::Status), last.type_);
        assert!(!last.more);
    }

    // upstream test: "Chunking: unchunked commands pass through"
    #[test]
    fn chunking_unchunked_commands_pass_through() {
        let mut chunking = Chunking::default();
        let meta = chunking.apply(Metadata::parse(b"t=q").unwrap());
        assert!(!chunking.active);
        assert_eq!(Some(EventType::Query), meta.type_);
    }
}
