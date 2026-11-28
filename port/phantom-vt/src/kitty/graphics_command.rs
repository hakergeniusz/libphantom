// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/kitty/graphics_command.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Mirrors upstream `src/terminal/kitty/graphics_command.zig`. Self-contained
//! APC parser: dense key/value table, state machine and command model.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    OutOfMemory,
    InvalidFormat,
    Overflow,
    InvalidCharacter,
    InvalidData,
}

/// Dense 52-slot key/value table plus a presence bitmap (upstream `KV`).
#[derive(Debug, Clone)]
struct Kv {
    values: [u32; 52],
    present: u64,
}

impl Default for Kv {
    fn default() -> Kv {
        Kv {
            values: [0; 52],
            present: 0,
        }
    }
}

impl Kv {
    fn index(key: u8) -> Option<usize> {
        match key {
            b'a'..=b'z' => Some((key - b'a') as usize),
            b'A'..=b'Z' => Some(26 + (key - b'A') as usize),
            _ => None,
        }
    }
    fn get(&self, key: u8) -> Option<u32> {
        let idx = Self::index(key)?;
        if self.present & (1u64 << idx) == 0 {
            return None;
        }
        Some(self.values[idx])
    }
    fn put(&mut self, key: u8, value: u32) {
        if let Some(idx) = Self::index(key) {
            self.values[idx] = value;
            self.present |= 1u64 << idx;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    ControlKey,
    ControlKeyIgnore,
    ControlValue,
    ControlValueIgnore,
    Data,
}

/// Parser for the bytes after the `G` in an `APC` kitty graphics sequence.
#[derive(Debug, Clone)]
pub struct Parser {
    kv: Kv,
    kv_temp: Vec<u8>,
    kv_current: u8,
    data: Vec<u8>,
    max_bytes: usize,
    state: State,
}

impl Parser {
    pub fn init(max_bytes: usize) -> Parser {
        Parser {
            kv: Kv::default(),
            kv_temp: Vec::with_capacity(11),
            kv_current: 0,
            data: Vec::new(),
            max_bytes,
            state: State::ControlKey,
        }
    }

    /// Parse a complete command string.
    pub fn parse_string(data: &str) -> Result<Command, ParseError> {
        let mut parser = Parser::init(1024 * 1024);
        for &c in data.as_bytes() {
            parser.feed(c)?;
        }
        parser.complete()
    }

    pub fn feed(&mut self, c: u8) -> Result<(), ParseError> {
        match self.state {
            State::ControlKey => match c {
                b'=' => {
                    if self.kv_temp.len() != 1 {
                        self.state = State::ControlValueIgnore;
                        self.kv_temp.clear();
                    } else {
                        self.kv_current = self.kv_temp[0];
                        self.kv_temp.clear();
                        self.state = State::ControlValue;
                    }
                }
                b';' => self.state = State::Data,
                _ => self.accumulate(c, State::ControlKeyIgnore)?,
            },
            State::ControlKeyIgnore => {
                if c == b'=' {
                    self.state = State::ControlValueIgnore;
                }
            }
            State::ControlValue => match c {
                b',' => self.finish_value(State::ControlKey)?,
                b';' => self.finish_value(State::Data)?,
                _ => self.accumulate(c, State::ControlValueIgnore)?,
            },
            State::ControlValueIgnore => match c {
                b',' => self.state = State::ControlKeyIgnore,
                b';' => self.state = State::Data,
                _ => {}
            },
            State::Data => {
                if self.data.len() >= self.max_bytes {
                    return Err(ParseError::OutOfMemory);
                }
                self.data.push(c);
            }
        }
        Ok(())
    }

    /// Bulk equivalent of `feed`; appends the whole remaining payload at once.
    pub fn feed_slice(&mut self, bytes: &[u8]) -> Result<(), ParseError> {
        let mut rem = bytes;
        while !rem.is_empty() {
            if self.state == State::Data {
                if self.data.len() + rem.len() > self.max_bytes {
                    return Err(ParseError::OutOfMemory);
                }
                self.data.extend_from_slice(rem);
                return Ok(());
            }
            self.feed(rem[0])?;
            rem = &rem[1..];
        }
        Ok(())
    }

    pub fn complete(&mut self) -> Result<Command, ParseError> {
        match self.state {
            State::ControlKey | State::ControlKeyIgnore => return Err(ParseError::InvalidFormat),
            State::ControlValue => self.finish_value(State::Data)?,
            State::ControlValueIgnore | State::Data => {}
        }

        let action = match self.kv.get(b'a') {
            Some(v) => {
                let c = u8::try_from(v).map_err(|_| ParseError::InvalidFormat)?;
                c
            }
            None => b't',
        };

        let control = match action {
            b'q' => Control::Query(Transmission::parse(&self.kv)?),
            b't' => Control::Transmit(Transmission::parse(&self.kv)?),
            b'T' => Control::TransmitAndDisplay {
                transmission: Transmission::parse(&self.kv)?,
                display: Display::parse(&self.kv),
            },
            b'p' => Control::Display(Display::parse(&self.kv)),
            b'd' => Control::Delete(Delete::parse(&self.kv)?),
            b'f' => Control::TransmitAnimationFrame(AnimationFrameLoading::parse(&self.kv)?),
            b'a' => Control::ControlAnimation(AnimationControl::parse(&self.kv)),
            b'c' => Control::ComposeAnimation(AnimationFrameComposition::parse(&self.kv)),
            _ => return Err(ParseError::InvalidFormat),
        };

        let quiet = match self.kv.get(b'q') {
            Some(0) => Quiet::No,
            Some(1) => Quiet::Ok,
            Some(_) => Quiet::Failures,
            None => Quiet::No,
        };

        let data = self.decode_data()?;
        Ok(Command {
            control,
            quiet,
            data,
        })
    }

    fn decode_data(&mut self) -> Result<Vec<u8>, ParseError> {
        if self.data.is_empty() {
            return Ok(Vec::new());
        }
        let max_len = crate::simd::base64::maxLen(&self.data);
        if max_len == 0 || max_len > self.data.len() {
            return Err(ParseError::InvalidData);
        }
        let mut buf = vec![0u8; max_len];
        let decoded = crate::simd::base64::decode(&self.data, &mut buf)
            .map_err(|_| ParseError::InvalidData)?;
        let mut out = decoded.to_vec();
        self.data.clear();
        Ok(std::mem::take(&mut out))
    }

    fn accumulate(&mut self, c: u8, overflow_state: State) -> Result<(), ParseError> {
        if self.kv_temp.len() >= 11 {
            self.state = overflow_state;
            self.kv_temp.clear();
            return Ok(());
        }
        self.kv_temp.push(c);
        Ok(())
    }

    fn finish_value(&mut self, next_state: State) -> Result<(), ParseError> {
        self.state = next_state;
        if self.kv_temp.len() == 1 {
            let c = self.kv_temp[0];
            if !(b'0'..=b'9').contains(&c) {
                self.kv.put(self.kv_current, c as u32);
                self.kv_temp.clear();
                return Ok(());
            }
        }
        let text = std::str::from_utf8(&self.kv_temp).map_err(|_| ParseError::InvalidCharacter)?;
        let v: u32 = match self.kv_current {
            b'z' | b'H' | b'V' => {
                let signed: i32 = parse_signed(text)?;
                signed as u32
            }
            _ => parse_unsigned(text)?,
        };
        self.kv.put(self.kv_current, v);
        self.kv_temp.clear();
        Ok(())
    }
}

fn parse_unsigned(s: &str) -> Result<u32, ParseError> {
    if s.is_empty() || !s.bytes().all(|c| c.is_ascii_digit()) {
        return Err(ParseError::InvalidCharacter);
    }
    s.parse::<u32>().map_err(|_| ParseError::Overflow)
}

fn parse_signed(s: &str) -> Result<i32, ParseError> {
    let digits = match s.strip_prefix('-') {
        Some(rest) => rest,
        None => match s.strip_prefix('+') {
            Some(rest) => rest,
            None => s,
        },
    };
    if digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) {
        return Err(ParseError::InvalidCharacter);
    }
    s.parse::<i32>().map_err(|_| ParseError::Overflow)
}

#[derive(Debug, Clone, Default)]
pub struct Response {
    pub id: u32,
    pub image_number: u32,
    pub placement_id: u32,
    pub frame: u32,
    pub message: String,
}

impl Response {
    pub fn new() -> Response {
        Response {
            message: "OK".to_string(),
            ..Response::default()
        }
    }

    /// Upstream `encode`: no output at all without an id or image number.
    pub fn encode(&self) -> String {
        if self.id == 0 && self.image_number == 0 {
            return String::new();
        }
        let mut out = String::from("\x1b_G");
        let mut prior = false;
        if self.id > 0 {
            out.push_str(&format!("i={}", self.id));
            prior = true;
        }
        if self.image_number > 0 {
            if prior {
                out.push(',');
            } else {
                prior = true;
            }
            out.push_str(&format!("I={}", self.image_number));
        }
        if self.placement_id > 0 {
            if prior {
                out.push(',');
            } else {
                prior = true;
            }
            out.push_str(&format!("p={}", self.placement_id));
        }
        if self.frame > 0 {
            if prior {
                out.push(',');
            }
            out.push_str(&format!("r={}", self.frame));
        }
        out.push(';');
        out.push_str(&self.message);
        out.push_str("\x1b\\");
        out
    }

    pub fn ok(&self) -> bool {
        self.message == "OK"
    }
    pub fn empty(&self) -> bool {
        self.id == 0 && self.image_number == 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quiet {
    No,
    Ok,
    Failures,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompositionMode {
    AlphaBlend,
    Overwrite,
}

impl Default for CompositionMode {
    fn default() -> CompositionMode {
        CompositionMode::AlphaBlend
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub control: Control,
    pub quiet: Quiet,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Control {
    Query(Transmission),
    Transmit(Transmission),
    TransmitAndDisplay {
        transmission: Transmission,
        display: Display,
    },
    Display(Display),
    Delete(Delete),
    TransmitAnimationFrame(AnimationFrameLoading),
    ControlAnimation(AnimationControl),
    ComposeAnimation(AnimationFrameComposition),
}

impl Control {
    pub fn as_delete(&self) -> Option<&Delete> {
        match self {
            Control::Delete(d) => Some(d),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transmission {
    pub format: Format,
    pub format_unknown: bool,
    pub medium: Medium,
    pub width: u32,
    pub height: u32,
    pub size: u32,
    pub offset: u32,
    pub image_id: u32,
    pub image_number: u32,
    pub placement_id: u32,
    pub compression: Compression,
    pub more_chunks: bool,
    pub usage: Usage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Rgb,
    Rgba,
    Png,
    GrayAlpha,
    Gray,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Medium {
    Direct,
    File,
    TemporaryFile,
    SharedMemory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compression {
    None,
    ZlibDeflate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Usage {
    pub transient: bool,
}

impl Default for Transmission {
    fn default() -> Transmission {
        Transmission {
            format: Format::Rgba,
            format_unknown: false,
            medium: Medium::Direct,
            width: 0,
            height: 0,
            size: 0,
            offset: 0,
            image_id: 0,
            image_number: 0,
            placement_id: 0,
            compression: Compression::None,
            more_chunks: false,
            usage: Usage::default(),
        }
    }
}

impl Transmission {
    fn parse(kv: &Kv) -> Result<Transmission, ParseError> {
        let mut result = Transmission::default();
        if let Some(v) = kv.get(b'f') {
            result.format = match v {
                24 => Format::Rgb,
                0 | 32 => Format::Rgba,
                100 => Format::Png,
                _ => {
                    result.format_unknown = true;
                    Format::Rgba
                }
            };
        }
        if let Some(v) = kv.get(b't') {
            let c = u8::try_from(v).map_err(|_| ParseError::InvalidFormat)?;
            result.medium = match c {
                b'd' => Medium::Direct,
                b'f' => Medium::File,
                b't' => Medium::TemporaryFile,
                b's' => Medium::SharedMemory,
                _ => return Err(ParseError::InvalidFormat),
            };
        }
        if let Some(v) = kv.get(b's') {
            result.width = v;
        }
        if let Some(v) = kv.get(b'v') {
            result.height = v;
        }
        if let Some(v) = kv.get(b'S') {
            result.size = v;
        }
        if let Some(v) = kv.get(b'O') {
            result.offset = v;
        }
        if let Some(v) = kv.get(b'i') {
            result.image_id = v;
        }
        if let Some(v) = kv.get(b'I') {
            result.image_number = v;
        }
        if let Some(v) = kv.get(b'p') {
            result.placement_id = v;
        }
        if let Some(v) = kv.get(b'o') {
            let c = u8::try_from(v).map_err(|_| ParseError::InvalidFormat)?;
            result.compression = match c {
                b'z' => Compression::ZlibDeflate,
                _ => return Err(ParseError::InvalidFormat),
            };
        }
        // "m" only applies to direct transmission (kitty/mpv behavior).
        if result.medium == Medium::Direct {
            if let Some(v) = kv.get(b'm') {
                result.more_chunks = v > 0;
            }
        }
        if let Some(v) = kv.get(b'N') {
            result.usage = Usage {
                transient: v & 1 != 0,
            };
        }
        Ok(result)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorMovement {
    After,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Display {
    pub image_id: u32,
    pub image_number: u32,
    pub placement_id: u32,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub x_offset: u32,
    pub y_offset: u32,
    pub columns: u32,
    pub rows: u32,
    pub cursor_movement: CursorMovement,
    pub virtual_placement: bool,
    pub parent_id: u32,
    pub parent_placement_id: u32,
    pub horizontal_offset: i32,
    pub vertical_offset: i32,
    pub z: i32,
}

impl Default for CursorMovement {
    fn default() -> CursorMovement {
        CursorMovement::After
    }
}

impl Display {
    fn parse(kv: &Kv) -> Display {
        let mut result = Display::default();
        macro_rules! copy {
            ($key:expr, $field:ident) => {
                if let Some(v) = kv.get($key) {
                    result.$field = v;
                }
            };
        }
        copy!(b'i', image_id);
        copy!(b'I', image_number);
        copy!(b'p', placement_id);
        copy!(b'x', x);
        copy!(b'y', y);
        copy!(b'w', width);
        copy!(b'h', height);
        copy!(b'X', x_offset);
        copy!(b'Y', y_offset);
        copy!(b'c', columns);
        copy!(b'r', rows);
        if let Some(v) = kv.get(b'C') {
            result.cursor_movement = if v == 1 {
                CursorMovement::None
            } else {
                CursorMovement::After
            };
        }
        if let Some(v) = kv.get(b'U') {
            result.virtual_placement = v != 0;
        }
        if let Some(v) = kv.get(b'z') {
            result.z = v as i32;
        }
        copy!(b'P', parent_id);
        copy!(b'Q', parent_placement_id);
        if let Some(v) = kv.get(b'H') {
            result.horizontal_offset = v as i32;
        }
        if let Some(v) = kv.get(b'V') {
            result.vertical_offset = v as i32;
        }
        result
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Background {
    pub a: u8,
    pub b: u8,
    pub g: u8,
    pub r: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationFrameLoading {
    pub transmission: Transmission,
    pub x: u32,
    pub y: u32,
    pub create_frame: u32,
    pub edit_frame: u32,
    pub gap_ms: i32,
    pub composition_mode: CompositionMode,
    pub background: Background,
}

impl Default for AnimationFrameLoading {
    fn default() -> AnimationFrameLoading {
        AnimationFrameLoading {
            transmission: Transmission::default(),
            x: 0,
            y: 0,
            create_frame: 0,
            edit_frame: 0,
            gap_ms: 0,
            composition_mode: CompositionMode::AlphaBlend,
            background: Background::default(),
        }
    }
}

impl AnimationFrameLoading {
    fn parse(kv: &Kv) -> Result<AnimationFrameLoading, ParseError> {
        let mut result = AnimationFrameLoading {
            transmission: Transmission::parse(kv)?,
            ..AnimationFrameLoading::default()
        };
        if let Some(v) = kv.get(b'x') {
            result.x = v;
        }
        if let Some(v) = kv.get(b'y') {
            result.y = v;
        }
        if let Some(v) = kv.get(b'c') {
            result.create_frame = v;
        }
        if let Some(v) = kv.get(b'r') {
            result.edit_frame = v;
        }
        if let Some(v) = kv.get(b'z') {
            result.gap_ms = v as i32;
        }
        if let Some(v) = kv.get(b'X') {
            result.composition_mode = if v == 1 {
                CompositionMode::Overwrite
            } else {
                CompositionMode::AlphaBlend
            };
        }
        if let Some(v) = kv.get(b'Y') {
            result.background = Background {
                a: v as u8,
                b: (v >> 8) as u8,
                g: (v >> 16) as u8,
                r: (v >> 24) as u8,
            };
        }
        Ok(result)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AnimationFrameComposition {
    pub image_id: u32,
    pub image_number: u32,
    pub placement_id: u32,
    pub dest_frame: u32,
    pub source_frame: u32,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub left_edge: u32,
    pub top_edge: u32,
    pub composition_mode: CompositionMode,
}

impl AnimationFrameComposition {
    fn parse(kv: &Kv) -> AnimationFrameComposition {
        let mut result = AnimationFrameComposition::default();
        macro_rules! copy {
            ($key:expr, $field:ident) => {
                if let Some(v) = kv.get($key) {
                    result.$field = v;
                }
            };
        }
        copy!(b'i', image_id);
        copy!(b'I', image_number);
        copy!(b'p', placement_id);
        copy!(b'c', dest_frame);
        copy!(b'r', source_frame);
        copy!(b'x', x);
        copy!(b'y', y);
        copy!(b'w', width);
        copy!(b'h', height);
        copy!(b'X', left_edge);
        copy!(b'Y', top_edge);
        if let Some(v) = kv.get(b'C') {
            result.composition_mode = if v == 0 {
                CompositionMode::AlphaBlend
            } else {
                CompositionMode::Overwrite
            };
        }
        result
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationAction {
    Invalid,
    Stop,
    RunWait,
    Run,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationControl {
    pub image_id: u32,
    pub image_number: u32,
    pub placement_id: u32,
    pub action: AnimationAction,
    pub frame: u32,
    pub gap_ms: i32,
    pub current_frame: u32,
    pub loops: u32,
}

impl AnimationControl {
    fn parse(kv: &Kv) -> AnimationControl {
        let mut result = AnimationControl {
            action: AnimationAction::Invalid,
            ..AnimationControl::default()
        };
        if let Some(v) = kv.get(b'i') {
            result.image_id = v;
        }
        if let Some(v) = kv.get(b'I') {
            result.image_number = v;
        }
        if let Some(v) = kv.get(b'p') {
            result.placement_id = v;
        }
        if let Some(v) = kv.get(b's') {
            result.action = match v {
                1 => AnimationAction::Stop,
                2 => AnimationAction::RunWait,
                3 => AnimationAction::Run,
                _ => AnimationAction::Invalid,
            };
        }
        if let Some(v) = kv.get(b'r') {
            result.frame = v;
        }
        if let Some(v) = kv.get(b'z') {
            result.gap_ms = v as i32;
        }
        if let Some(v) = kv.get(b'c') {
            result.current_frame = v;
        }
        if let Some(v) = kv.get(b'v') {
            result.loops = v;
        }
        result
    }
}

impl Default for AnimationControl {
    fn default() -> AnimationControl {
        AnimationControl {
            image_id: 0,
            image_number: 0,
            placement_id: 0,
            action: AnimationAction::Invalid,
            frame: 0,
            gap_ms: 0,
            current_frame: 0,
            loops: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delete {
    pub image_id: u32,
    pub image_number: u32,
    pub placement_id: u32,
    pub action: DeleteAction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeleteAction {
    All(bool),
    Id {
        delete: bool,
        image_id: u32,
        placement_id: u32,
    },
    Newest {
        delete: bool,
        image_number: u32,
        placement_id: u32,
    },
    IntersectCursor(bool),
    AnimationFrames {
        delete: bool,
        image_id: u32,
        image_number: u32,
        frame: u32,
    },
    IntersectCell {
        delete: bool,
        x: u32,
        y: u32,
    },
    IntersectCellZ {
        delete: bool,
        x: u32,
        y: u32,
        z: i32,
    },
    Range {
        delete: bool,
        first: u32,
        last: u32,
    },
    Column {
        delete: bool,
        x: u32,
    },
    Row {
        delete: bool,
        y: u32,
    },
    Z {
        delete: bool,
        z: i32,
    },
}

impl Delete {
    fn parse(kv: &Kv) -> Result<Delete, ParseError> {
        let what = match kv.get(b'd') {
            Some(v) => u8::try_from(v).map_err(|_| ParseError::InvalidFormat)?,
            None => b'a',
        };
        let get = |key| kv.get(key).unwrap_or(0);
        let action = match what {
            b'a' | b'A' => DeleteAction::All(what == b'A'),
            b'i' | b'I' => DeleteAction::Id {
                delete: what == b'I',
                image_id: get(b'i'),
                placement_id: get(b'p'),
            },
            b'n' | b'N' => DeleteAction::Newest {
                delete: what == b'N',
                image_number: get(b'I'),
                placement_id: get(b'p'),
            },
            b'c' | b'C' => DeleteAction::IntersectCursor(what == b'C'),
            b'f' | b'F' => DeleteAction::AnimationFrames {
                delete: what == b'F',
                image_id: get(b'i'),
                image_number: get(b'I'),
                frame: get(b'r'),
            },
            b'p' | b'P' => DeleteAction::IntersectCell {
                delete: what == b'P',
                x: get(b'x'),
                y: get(b'y'),
            },
            b'q' | b'Q' => DeleteAction::IntersectCellZ {
                delete: what == b'Q',
                x: get(b'x'),
                y: get(b'y'),
                z: get(b'z') as i32,
            },
            b'r' | b'R' => DeleteAction::Range {
                delete: what == b'R',
                first: get(b'x'),
                last: get(b'y'),
            },
            b'x' | b'X' => DeleteAction::Column {
                delete: what == b'X',
                x: get(b'x'),
            },
            b'y' | b'Y' => DeleteAction::Row {
                delete: what == b'Y',
                y: get(b'y'),
            },
            b'z' | b'Z' => DeleteAction::Z {
                delete: what == b'Z',
                z: get(b'z') as i32,
            },
            _ => return Err(ParseError::InvalidFormat),
        };
        Ok(Delete {
            image_id: get(b'i'),
            image_number: get(b'I'),
            placement_id: get(b'p'),
            action,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(input: &str) -> Command {
        Parser::parse_string(input).unwrap()
    }

    // upstream test: "transmission command"
    #[test]
    fn transmission_command() {
        let command = parse("f=24,s=10,v=20");
        let Control::Transmit(v) = &command.control else {
            panic!("expected transmit");
        };
        assert_eq!(Format::Rgb, v.format);
        assert_eq!(10, v.width);
        assert_eq!(20, v.height);
        assert!(!v.usage.transient);
    }

    // upstream test: "transmission command with transient hint"
    #[test]
    fn transmission_command_with_transient_hint() {
        let command = parse("f=24,s=10,v=20,N=1");
        let Control::Transmit(v) = &command.control else {
            panic!("expected transmit");
        };
        assert_eq!(Format::Rgb, v.format);
        assert_eq!(10, v.width);
        assert_eq!(20, v.height);
        assert!(v.usage.transient);
    }

    // upstream test: "feedSlice matches per-byte feed"
    #[test]
    fn feedSlice_matches_per_byte_feed() {
        let input = "f=24,s=10,v=20;aGVsbG8gd29ybGQ=";
        let c1 = parse(input);
        let mut p2 = Parser::init(1024 * 1024);
        p2.feed_slice(input.as_bytes()).unwrap();
        let c2 = p2.complete().unwrap();
        assert!(matches!(c1.control, Control::Transmit(_)));
        assert!(matches!(c2.control, Control::Transmit(_)));
        assert_eq!(c1.data, c2.data);
    }

    // upstream test: "feedSlice across slice boundaries"
    #[test]
    fn feedSlice_across_slice_boundaries() {
        let mut p = Parser::init(1024 * 1024);
        p.feed_slice(b"f=24,s=10").unwrap();
        p.feed_slice(b",v=20;aGVsbG8g").unwrap();
        p.feed_slice(b"d29ybGQ=").unwrap();
        let command = p.complete().unwrap();
        assert!(matches!(command.control, Control::Transmit(_)));
        assert_eq!(b"hello world", command.data.as_slice());
    }

    // upstream test: "feedSlice respects max_bytes"
    #[test]
    fn feedSlice_respects_max_bytes() {
        let mut p = Parser::init(4);
        p.feed_slice(b"f=24;ab").unwrap();
        assert_eq!(Err(ParseError::OutOfMemory), p.feed_slice(b"cde"));
    }

    // upstream test: "transmission ignores 'm' if medium is not direct"
    #[test]
    fn transmission_ignores_m_if_medium_is_not_direct() {
        let command = parse("a=t,t=t,m=1");
        let Control::Transmit(v) = &command.control else {
            panic!("expected transmit");
        };
        assert_eq!(Medium::TemporaryFile, v.medium);
        assert!(!v.more_chunks);
    }

    // upstream test: "transmission respects 'm' if medium is direct"
    #[test]
    fn transmission_respects_m_if_medium_is_direct() {
        let command = parse("a=t,t=d,m=1");
        let Control::Transmit(v) = &command.control else {
            panic!("expected transmit");
        };
        assert_eq!(Medium::Direct, v.medium);
        assert!(v.more_chunks);
    }

    // upstream test: "query command"
    #[test]
    fn query_command() {
        let command = parse("i=31,s=1,v=1,a=q,t=d,f=24;QUFBQQ");
        let Control::Query(v) = &command.control else {
            panic!("expected query");
        };
        assert_eq!(Medium::Direct, v.medium);
        assert_eq!(1, v.width);
        assert_eq!(1, v.height);
        assert_eq!(31, v.image_id);
        assert_eq!(b"AAAA", command.data.as_slice());
    }

    // upstream test: "display command"
    #[test]
    fn display_command() {
        let command = parse("a=p,U=1,i=31,c=80,r=120");
        let Control::Display(v) = &command.control else {
            panic!("expected display");
        };
        assert_eq!(80, v.columns);
        assert_eq!(120, v.rows);
        assert_eq!(31, v.image_id);
    }

    // upstream test: "delete command"
    #[test]
    fn delete_command() {
        let command = parse("a=d,d=p,x=3,y=4");
        let DeleteAction::IntersectCell {
            delete,
            x,
            y,
        } = &command.control.as_delete().unwrap().action
        else {
            panic!("expected intersect_cell");
        };
        assert!(!delete);
        assert_eq!(&3, x);
        assert_eq!(&4, y);
    }

    // upstream test: "no control data"
    #[test]
    fn no_control_data() {
        let command = parse(";QUFBQQ");
        assert!(matches!(command.control, Control::Transmit(_)));
        assert_eq!(b"AAAA", command.data.as_slice());
    }

    // upstream test: "ignore unknown keys (long)"
    #[test]
    fn ignore_unknown_keys_long() {
        let command = parse("f=24,s=10,v=20,hello=world");
        let Control::Transmit(v) = &command.control else {
            panic!("expected transmit");
        };
        assert_eq!(Format::Rgb, v.format);
        assert_eq!(10, v.width);
        assert_eq!(20, v.height);
    }

    // upstream test: "ignore unknown keys (non-letter)"
    #[test]
    fn ignore_unknown_keys_non_letter() {
        let command = parse("f=24,s=10,v=20,!=1");
        let Control::Transmit(v) = &command.control else {
            panic!("expected transmit");
        };
        assert_eq!(Format::Rgb, v.format);
        assert_eq!(10, v.width);
        assert_eq!(20, v.height);
    }

    // upstream test: "ignore very long values"
    #[test]
    fn ignore_very_long_values() {
        let command = parse("f=24,s=10,v=2000000000000000000000000000000000000000");
        let Control::Transmit(v) = &command.control else {
            panic!("expected transmit");
        };
        assert_eq!(Format::Rgb, v.format);
        assert_eq!(10, v.width);
        assert_eq!(0, v.height);
    }

    // upstream test: "ensure very large negative values don't get skipped"
    #[test]
    fn ensure_very_large_negative_values_dont_get_skipped() {
        let command = parse("a=p,i=1,z=-2000000000");
        let Control::Display(v) = &command.control else {
            panic!("expected display");
        };
        assert_eq!(1, v.image_id);
        assert_eq!(-2000000000, v.z);
    }

    // upstream test: "ensure proper overflow error for u32"
    #[test]
    fn ensure_proper_overflow_error_for_u32() {
        let mut p = Parser::init(1024 * 1024);
        for &c in b"a=p,i=10000000000" {
            p.feed(c).unwrap();
        }
        assert_eq!(Err(ParseError::Overflow), p.complete());
    }

    // upstream test: "ensure proper overflow error for i32"
    #[test]
    fn ensure_proper_overflow_error_for_i32() {
        let mut p = Parser::init(1024 * 1024);
        for &c in b"a=p,i=1,z=-9999999999" {
            p.feed(c).unwrap();
        }
        assert_eq!(Err(ParseError::Overflow), p.complete());
    }

    // upstream test: "all i32 values"
    #[test]
    fn all_i32_values() {
        let command = parse("a=p,i=1,z=-1");
        let Control::Display(v) = &command.control else {
            panic!("expected display");
        };
        assert_eq!(1, v.image_id);
        assert_eq!(-1, v.z);

        let command = parse("a=p,i=1,H=-1");
        let Control::Display(v) = &command.control else {
            panic!("expected display");
        };
        assert_eq!(1, v.image_id);
        assert_eq!(-1, v.horizontal_offset);

        let command = parse("a=p,i=1,V=-1");
        let Control::Display(v) = &command.control else {
            panic!("expected display");
        };
        assert_eq!(1, v.image_id);
        assert_eq!(-1, v.vertical_offset);
    }

    // upstream test: "response: encode nothing without ID or image number"
    #[test]
    fn response_encode_nothing_without_ID_or_image_number() {
        assert_eq!("", Response::new().encode());
    }
    // upstream test: "response: encode with only image id"
    #[test]
    fn response_encode_with_only_image_id() {
        let mut r = Response::new();
        r.id = 4;
        assert_eq!("\x1b_Gi=4;OK\x1b\\", r.encode());
    }
    // upstream test: "response: encode with only image number"
    #[test]
    fn response_encode_with_only_image_number() {
        let mut r = Response::new();
        r.image_number = 4;
        assert_eq!("\x1b_GI=4;OK\x1b\\", r.encode());
    }
    // upstream test: "response: encode with image ID and number"
    #[test]
    fn response_encode_with_image_ID_and_number() {
        let mut r = Response::new();
        r.id = 12;
        r.image_number = 4;
        assert_eq!("\x1b_Gi=12,I=4;OK\x1b\\", r.encode());
    }

    fn delete_range(input: &str) -> (bool, u32, u32) {
        let command = parse(input);
        let DeleteAction::Range {
            delete,
            first,
            last,
        } = &command.control.as_delete().unwrap().action
        else {
            panic!("expected range");
        };
        (*delete, *first, *last)
    }

    // upstream test: "delete range command 1"
    #[test]
    fn delete_range_command_1() {
        assert_eq!((false, 3, 4), delete_range("a=d,d=r,x=3,y=4"));
    }
    // upstream test: "delete range command 2"
    #[test]
    fn delete_range_command_2() {
        assert_eq!((true, 5, 11), delete_range("a=d,d=R,x=5,y=11"));
    }
    // upstream test: "delete range command 3"
    #[test]
    fn delete_range_command_3() {
        assert_eq!((true, 5, 4), delete_range("a=d,d=R,x=5,y=4"));
    }
    // upstream test: "delete range command 4"
    #[test]
    fn delete_range_command_4() {
        assert_eq!((true, 5, 0), delete_range("a=d,d=R,x=5"));
    }
    // upstream test: "delete range command 5"
    #[test]
    fn delete_range_command_5() {
        assert_eq!((true, 0, 5), delete_range("a=d,d=R,y=5"));
    }
    // upstream test: "delete range command 6"
    #[test]
    fn delete_range_command_6() {
        assert_eq!((false, 0, 0), delete_range("a=d,d=r"));
    }

    // upstream test: "unknown format value is deferred to execution"
    #[test]
    fn unknown_format_value_is_deferred_to_execution() {
        let command = parse("a=t,f=42,i=31,s=1,v=1");
        let Control::Transmit(v) = &command.control else {
            panic!("expected transmit");
        };
        assert!(v.format_unknown);
        assert_eq!(31, v.image_id);
    }
    // upstream test: "zero format value is rgba"
    #[test]
    fn zero_format_value_is_rgba() {
        let command = parse("a=t,f=0,i=31,s=1,v=1");
        let Control::Transmit(v) = &command.control else {
            panic!("expected transmit");
        };
        assert!(!v.format_unknown);
        assert_eq!(Format::Rgba, v.format);
    }
    // upstream test: "known format values are not unknown"
    #[test]
    fn known_format_values_are_not_unknown() {
        for (input, expected) in [
            ("f=24", Format::Rgb),
            ("f=32", Format::Rgba),
            ("f=100", Format::Png),
        ] {
            let command = parse(input);
            let Control::Transmit(v) = &command.control else {
                panic!("expected transmit");
            };
            assert!(!v.format_unknown);
            assert_eq!(expected, v.format);
        }
    }
    // upstream test: "quiet value above two suppresses all responses"
    #[test]
    fn quiet_value_above_two_suppresses_all_responses() {
        assert_eq!(Quiet::Failures, parse("a=t,q=3,i=31,s=1,v=1").quiet);
    }
    // upstream test: "cursor movement value above one moves the cursor"
    #[test]
    fn cursor_movement_value_above_one_moves_the_cursor() {
        let command = parse("a=p,i=31,C=2");
        let Control::Display(v) = &command.control else {
            panic!("expected display");
        };
        assert_eq!(CursorMovement::After, v.cursor_movement);
    }
    // upstream test: "virtual placement value above one is virtual"
    #[test]
    fn virtual_placement_value_above_one_is_virtual() {
        let command = parse("a=p,i=31,U=2");
        let Control::Display(v) = &command.control else {
            panic!("expected display");
        };
        assert!(v.virtual_placement);
    }
    // upstream test: "animation frame composition value above one alpha blends"
    #[test]
    fn animation_frame_composition_value_above_one_alpha_blends() {
        let command = parse("a=f,i=31,X=2");
        let Control::TransmitAnimationFrame(v) = &command.control else {
            panic!("expected frame loading");
        };
        assert_eq!(CompositionMode::AlphaBlend, v.composition_mode);
    }
    // upstream test: "animation compose value above one overwrites"
    #[test]
    fn animation_compose_value_above_one_overwrites() {
        let command = parse("a=c,i=31,C=2");
        let Control::ComposeAnimation(v) = &command.control else {
            panic!("expected compose animation");
        };
        assert_eq!(CompositionMode::Overwrite, v.composition_mode);
    }
    // upstream test: "animation control action above three is ignored"
    #[test]
    fn animation_control_action_above_three_is_ignored() {
        let command = parse("a=a,i=31,s=4");
        let Control::ControlAnimation(v) = &command.control else {
            panic!("expected control animation");
        };
        assert_eq!(AnimationAction::Invalid, v.action);
    }
    // upstream test: "unknown flag key values still fail parsing"
    #[test]
    fn unknown_flag_key_values_still_fail_parsing() {
        for input in ["a=z,i=31", "a=d,d=w,i=31", "a=t,t=q,i=31", "a=t,o=q,i=31"] {
            assert_eq!(
                Err(ParseError::InvalidFormat),
                Parser::parse_string(input).map(|_| ())
            );
        }
    }
}
