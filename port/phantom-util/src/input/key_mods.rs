// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/input/key_mods.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Modifier bitmask and key-remap set. Mirrors upstream/src/input/key_mods.zig.

/// Aliases for modifier names (upstream `alias`).
pub const ALIAS: [(&str, &str); 5] = [
    ("cmd", "super"),
    ("command", "super"),
    ("opt", "alt"),
    ("option", "alt"),
    ("control", "ctrl"),
];

/// A single modifier (upstream `Mod`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mod {
    Shift,
    Ctrl,
    Alt,
    Super,
}

/// The side a modifier was pressed on. Upstream `Mod.Side`, left = 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Side {
    #[default]
    Left,
    Right,
}

/// Backing bits for the four standard modifiers (upstream `Mods.Keys`, u4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Keys(u8);

impl Keys {
    pub fn int(self) -> u8 {
        self.0
    }
}

/// Backing bits for the four modifier sides (upstream `Mods.Side`, u4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sides(u8);

impl Sides {
    pub fn int(self) -> u8 {
        self.0
    }
    pub fn shift(self) -> Side {
        if self.0 & 0b0001 != 0 { Side::Right } else { Side::Left }
    }
    pub fn ctrl(self) -> Side {
        if self.0 & 0b0010 != 0 { Side::Right } else { Side::Left }
    }
    pub fn alt(self) -> Side {
        if self.0 & 0b0100 != 0 { Side::Right } else { Side::Left }
    }
    pub fn super_key(self) -> Side {
        if self.0 & 0b1000 != 0 { Side::Right } else { Side::Left }
    }
    pub fn with(mut self, name: &str, side: Side) -> Self {
        let bit = match name {
            "shift" => 0b0001,
            "ctrl" => 0b0010,
            "alt" => 0b0100,
            "super" => 0b1000,
            _ => return self,
        };
        if side == Side::Right {
            self.0 |= bit;
        } else {
            self.0 &= !bit;
        }
        self
    }
}

/// A bitmask for all key modifiers. Backing is u16 with the exact upstream
/// layout: shift, ctrl, alt, super, caps_lock, num_lock, then 4 side bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Mods {
    bits: u16,
}

impl Mods {
    pub const Backing: u16 = 16;

    /// Construction with named fields, mirroring upstream struct literals.
    pub const fn new(
        shift: bool,
        ctrl: bool,
        alt: bool,
        super_key: bool,
        caps_lock: bool,
        num_lock: bool,
        sides: u8,
    ) -> Self {
        let mut bits: u16 = 0;
        if shift { bits |= 1 << 0; }
        if ctrl { bits |= 1 << 1; }
        if alt { bits |= 1 << 2; }
        if super_key { bits |= 1 << 3; }
        if caps_lock { bits |= 1 << 4; }
        if num_lock { bits |= 1 << 5; }
        bits |= (sides as u16) << 6;
        Self { bits }
    }

    pub const fn from_bits(bits: u16) -> Self {
        Self { bits }
    }

    pub fn int(self) -> u16 {
        self.bits
    }
    pub fn shift(self) -> bool { self.bits & (1 << 0) != 0 }
    pub fn ctrl(self) -> bool { self.bits & (1 << 1) != 0 }
    pub fn alt(self) -> bool { self.bits & (1 << 2) != 0 }
    pub fn super_key(self) -> bool { self.bits & (1 << 3) != 0 }
    pub fn caps_lock(self) -> bool { self.bits & (1 << 4) != 0 }
    pub fn num_lock(self) -> bool { self.bits & (1 << 5) != 0 }
    pub fn sides(self) -> Sides {
        Sides(((self.bits >> 6) & 0x0f) as u8)
    }

    pub const fn with_shift(mut self, v: bool) -> Self { self.set(0, v); self }
    pub const fn with_ctrl(mut self, v: bool) -> Self { self.set(1, v); self }
    pub const fn with_alt(mut self, v: bool) -> Self { self.set(2, v); self }
    pub const fn with_super(mut self, v: bool) -> Self { self.set(3, v); self }
    pub const fn with_caps_lock(mut self, v: bool) -> Self { self.set(4, v); self }
    pub const fn with_num_lock(mut self, v: bool) -> Self { self.set(5, v); self }
    const fn set(&mut self, bit: u16, v: bool) {
        if v { self.bits |= 1 << bit; } else { self.bits &= !(1 << bit); }
    }
    pub fn with_side(mut self, name: &str, side: Side) -> Self {
        let s = self.sides().with(name, side);
        self.bits = (self.bits & !(0x0f << 6)) | ((s.int() as u16) << 6);
        self
    }

    /// Mask with all side bits set (upstream `side_mask`).
    pub const fn side_mask() -> Self {
        Self { bits: 0x0f << 6 }
    }

    /// True if no modifiers are set (upstream `empty`).
    pub fn empty(self) -> bool {
        self.int() == 0
    }

    /// Equality via the backing integer (upstream `equal`).
    pub fn equal(self, other: Mods) -> bool {
        self.int() == other.int()
    }

    /// Only the four standard modifiers (upstream `keys`).
    pub fn keys(self) -> Keys {
        Keys((self.int() & 0x0f) as u8)
    }

    /// Mods relevant to bindings: drops lock keys and side data.
    pub fn binding(self) -> Mods {
        Self::new(
            self.shift(),
            self.ctrl(),
            self.alt(),
            self.super_key(),
            false,
            false,
            0,
        )
    }

    /// `self &~ other` (upstream `unset`).
    pub fn unset(self, other: Mods) -> Mods {
        Self::from_bits(self.int() & !other.int())
    }

    /// Mods without lock keys (upstream `withoutLocks`).
    pub fn without_locks(self) -> Mods {
        Self::from_bits(self.int() & !((1 << 4) | (1 << 5)))
    }

    /// Translation mods (upstream `translation`). Upstream gates the
    /// option-as-alt branch with `comptime builtin.target.os.tag.isDarwin()`;
    /// the Rust seam exposes `OptionAsAlt` on every target, so the pure logic
    /// is ported unconditionally. `OptionAsAlt::False` (the Linux default)
    /// keeps the identity behavior, so no Linux key encoding changes.
    pub fn translation(self, option_as_alt: crate::input::config::OptionAsAlt) -> Mods {
        use crate::input::config::OptionAsAlt;

        let mut result = self;
        'alt: {
            match option_as_alt {
                OptionAsAlt::False => break 'alt,
                OptionAsAlt::True => {}
                OptionAsAlt::Left => {
                    if self.sides().alt() == Side::Right {
                        break 'alt;
                    }
                }
                OptionAsAlt::Right => {
                    if self.sides().alt() == Side::Left {
                        break 'alt;
                    }
                }
            }
            result = result.with_alt(false);
        }
        result
    }

    /// True if super is on (macOS) or ctrl (elsewhere). This Linux port
    /// always checks ctrl (upstream compiles the Darwin branch out here).
    pub fn ctrl_or_super(self) -> bool {
        self.ctrl()
    }
}

/// Modifier remapping set (upstream `RemapSet`).
#[derive(Debug, Clone, Default)]
pub struct RemapSet {
    /// Insertion-ordered map of from-mods to to-mods.
    pub map: Vec<(Mods, Mods)>,
    pub mask: Mask,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    MissingAssignment,
    InvalidMod,
    InvalidValue,
    OutOfMemory,
}

impl RemapSet {
    pub const EMPTY: RemapSet = RemapSet { map: Vec::new(), mask: Mask::EMPTY };

    /// Parse from CLI input (upstream `parseCLI`). Empty resets the set.
    pub fn parse_cli(&mut self, input: Option<&str>) -> Result<(), ParseError> {
        let value = input.unwrap_or("");
        if value.is_empty() {
            self.map.clear();
            self.mask = Mask::EMPTY;
            return Ok(());
        }
        match self.parse(value) {
            Ok(()) => Ok(()),
            Err(_) => Err(ParseError::InvalidValue),
        }
    }

    /// Parse a single remap (upstream `parse`); `ParseError::OutOfMemory`
    /// stands in for Zig allocator failures (Vec growth aborts in Rust).
    pub fn parse(&mut self, input: &str) -> Result<(), ParseError> {
        let eql = input.find('=').ok_or(ParseError::MissingAssignment)?;
        let (from_raw, to_raw) = (&input[..eql], &input[eql + 1..]);

        let (to_mod, to_side) = parse_mod(to_raw)?;
        let to = init_mods(to_mod, to_side.unwrap_or(Side::Left));

        let (from_mod, from_side) = parse_mod(from_raw)?;
        if let Some(side) = from_side {
            let from = init_mods(from_mod, side);
            self.map_push(from, to);
            self.mask.update(from);
            return Ok(());
        }

        let from_left = init_mods(from_mod, Side::Left);
        let from_right = init_mods(from_mod, Side::Right);
        self.map_push(from_left, to);
        self.map_push(from_right, to);
        self.mask.update(from_left);
        self.mask.update(from_right);
        Ok(())
    }

    fn map_push(&mut self, from: Mods, to: Mods) {
        if let Some(entry) = self.map.iter_mut().find(|(k, _)| k.equal(from)) {
            entry.1 = to;
        } else {
            self.map.push((from, to));
        }
    }

    /// Sort so right-sided sources win (upstream `finalize`).
    pub fn finalize(&mut self) {
        let side_mask = Mods::side_mask().int();
        self.map.sort_by_key(|(k, _)| {
            if k.int() & side_mask != 0 { 1 } else { 0 }
        });
    }

    /// Apply a remap (upstream `apply`).
    pub fn apply(&self, mods: Mods) -> Mods {
        if !self.is_remapped(mods) {
            return mods;
        }
        let mods_binding = mods.keys().int();
        let mods_sides = mods.sides().int();
        for (from, to) in &self.map {
            let from_binding = from.keys().int();
            if mods_binding & from_binding != from_binding {
                continue;
            }
            let from_sides = from.sides().int();
            if (mods_sides ^ from_sides) & from_binding != 0 {
                continue;
            }
            return Mods::from_bits((mods.int() & !from.int()) | to.int());
        }
        mods
    }

    pub fn is_remapped(&self, mods: Mods) -> bool {
        self.mask.matches(mods)
    }

    pub fn clone_set(&self) -> RemapSet {
        self.clone()
    }

    pub fn equal(&self, other: &RemapSet) -> bool {
        self.map.len() == other.map.len()
            && self.map.iter().all(|(k, v)| {
                other.map.iter().find(|(ok, _)| ok.equal(*k))
                    .map_or(false, |(_, ov)| ov.equal(*v))
            })
    }

    fn format_mod(mods: Mods) -> String {
        for name in ["shift", "ctrl", "alt", "super"] {
            let is_set = match name {
                "shift" => mods.shift(),
                "ctrl" => mods.ctrl(),
                "alt" => mods.alt(),
                _ => mods.super_key(),
            };
            if is_set {
                let side = match name {
                    "shift" => mods.sides().shift(),
                    "ctrl" => mods.sides().ctrl(),
                    "alt" => mods.sides().alt(),
                    _ => mods.sides().super_key(),
                };
                let prefix = if side == Side::Right { "right_" } else { "left_" };
                return format!("{}{}", prefix, name);
            }
        }
        String::new()
    }

    /// Formats entries like upstream `formatEntry` via config's formatter:
    /// `"key-remap = <from>=<to>\n"` (one line per entry).
    pub fn format_entry(&self) -> String {
        if self.map.is_empty() {
            return "key-remap = \n".to_string();
        }
        let mut out = String::new();
        for (from, to) in &self.map {
            out.push_str(&format!(
                "key-remap = {}={}\n",
                Self::format_mod(*from),
                Self::format_mod(*to),
            ));
        }
        out
    }
}

fn parse_mod(input: &str) -> Result<(Mod, Option<Side>), ParseError> {
    let (side_str, mod_str) = match input.find('_') {
        Some(idx) => (&input[..idx], &input[idx + 1..]),
        None => ("", input),
    };
    let m = match mod_str {
        "shift" => Mod::Shift,
        "ctrl" => Mod::Ctrl,
        "alt" => Mod::Alt,
        "super" => Mod::Super,
        _ => {
            let mut found = None;
            for (alias, target) in ALIAS {
                if mod_str == alias {
                    found = Some(match target {
                        "shift" => Mod::Shift,
                        "ctrl" => Mod::Ctrl,
                        "alt" => Mod::Alt,
                        _ => Mod::Super,
                    });
                    break;
                }
            }
            found.ok_or(ParseError::InvalidMod)?
        }
    };
    let side = if side_str.is_empty() {
        None
    } else {
        Some(match side_str {
            "left" => Side::Left,
            "right" => Side::Right,
            _ => return Err(ParseError::InvalidMod),
        })
    };
    Ok((m, side))
}

fn init_mods(m: Mod, side: Side) -> Mods {
    let name = match m {
        Mod::Shift => "shift",
        Mod::Ctrl => "ctrl",
        Mod::Alt => "alt",
        Mod::Super => "super",
    };
    let mut mods = Mods::default();
    match name {
        "shift" => mods = mods.with_shift(true),
        "ctrl" => mods = mods.with_ctrl(true),
        "alt" => mods = mods.with_alt(true),
        _ => mods = mods.with_super(true),
    }
    mods.with_side(name, side)
}

/// Fast pre-check mask for remapped modifier sides (upstream `Mask`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Mask {
    keys: u8,
    left_sides: u8,
    right_sides: u8,
}

impl Mask {
    pub const EMPTY: Mask = Mask { keys: 0, left_sides: 0, right_sides: 0 };

    pub fn update(&mut self, mods: Mods) {
        let keys = mods.keys().int();
        self.keys |= keys;
        let sides = mods.sides().int();
        self.left_sides |= keys & !sides;
        self.right_sides |= keys & sides;
    }

    pub fn matches(&self, mods: Mods) -> bool {
        let active = mods.keys().int() & self.keys;
        if active == 0 {
            return false;
        }
        let sides = mods.sides().int();
        let side_match = (!sides & self.left_sides) | (sides & self.right_sides);
        active & side_match != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn m(shift: bool, ctrl: bool, alt: bool, super_key: bool, side: (&str, Side)) -> Mods {
        Mods::new(shift, ctrl, alt, super_key, false, false, 0).with_side(side.0, side.1)
    }
    fn plain(shift: bool, ctrl: bool, alt: bool, super_key: bool) -> Mods {
        Mods::new(shift, ctrl, alt, super_key, false, false, 0)
    }

    // upstream test { (For our own understanding) }
    #[test]
    fn mods_bit_layout() {
        assert_eq!(Mods::default().int(), 0b0);
        assert_eq!(plain(true, false, false, false).int(), 0b0000_0001);
    }

    // upstream test "translation macos-option-as-alt"
    #[test]
    fn translation_macos_option_as_alt() {
        use crate::input::config::OptionAsAlt;

        // Unset
        let mods = Mods::default();
        assert_eq!(mods.translation(OptionAsAlt::True), mods);

        // Set
        let mods = Mods::default().with_alt(true);
        assert_eq!(mods.translation(OptionAsAlt::True), Mods::default());

        // Set but disabled
        let mods = Mods::default().with_alt(true);
        assert_eq!(mods.translation(OptionAsAlt::False), mods);

        // Set wrong side
        let mods = Mods::default().with_alt(true).with_side("alt", Side::Right);
        assert_eq!(mods.translation(OptionAsAlt::Left), mods);
        let mods = Mods::default().with_alt(true).with_side("alt", Side::Left);
        assert_eq!(mods.translation(OptionAsAlt::Right), mods);

        // Set with other mods
        let mods = Mods::default().with_alt(true).with_shift(true);
        assert_eq!(
            mods.translation(OptionAsAlt::True),
            Mods::default().with_shift(true)
        );
    }

    // upstream test "RemapSet: unsided remap creates both left and right mappings"
    #[test]
    fn remapset_unsided_remap_creates_both_left_and_right_mappings() {
        let mut set = RemapSet::EMPTY;
        set.parse("ctrl=super").unwrap();
        set.finalize();
        assert_eq!(plain(false, false, false, true), set.apply(m(false, true, false, false, ("ctrl", Side::Left))));
        assert_eq!(plain(false, false, false, true), set.apply(m(false, true, false, false, ("ctrl", Side::Right))));
    }

    // upstream test "RemapSet: sided from only maps that side"
    #[test]
    fn remapset_sided_from_only_maps_that_side() {
        let mut set = RemapSet::EMPTY;
        set.parse("left_alt=ctrl").unwrap();
        set.finalize();
        let left_alt = m(false, false, true, false, ("alt", Side::Left));
        let left_ctrl = m(false, true, false, false, ("ctrl", Side::Left));
        assert_eq!(left_ctrl, set.apply(left_alt));
        let right_alt = m(false, false, true, false, ("alt", Side::Right));
        assert_eq!(right_alt, set.apply(right_alt));
    }

    // upstream test "RemapSet: sided to"
    #[test]
    fn remapset_sided_to() {
        let mut set = RemapSet::EMPTY;
        set.parse("ctrl=right_super").unwrap();
        set.finalize();
        let left_ctrl = m(false, true, false, false, ("ctrl", Side::Left));
        let right_super = m(false, false, false, true, ("super", Side::Right));
        assert_eq!(right_super, set.apply(left_ctrl));
    }

    // upstream test "RemapSet: both sides specified"
    #[test]
    fn remapset_both_sides_specified() {
        let mut set = RemapSet::EMPTY;
        set.parse("left_shift=right_ctrl").unwrap();
        set.finalize();
        let left_shift = m(true, false, false, false, ("shift", Side::Left));
        let right_ctrl = m(false, true, false, false, ("ctrl", Side::Right));
        assert_eq!(right_ctrl, set.apply(left_shift));
    }

    // upstream test "RemapSet: multiple parses accumulate"
    #[test]
    fn remapset_multiple_parses_accumulate() {
        let mut set = RemapSet::EMPTY;
        set.parse("left_ctrl=super").unwrap();
        set.parse("left_alt=ctrl").unwrap();
        set.finalize();
        let left_ctrl = m(false, true, false, false, ("ctrl", Side::Left));
        let left_super = m(false, false, false, true, ("super", Side::Left));
        assert_eq!(left_super, set.apply(left_ctrl));
        let left_alt = m(false, false, true, false, ("alt", Side::Left));
        let left_ctrl_result = m(false, true, false, false, ("ctrl", Side::Left));
        assert_eq!(left_ctrl_result, set.apply(left_alt));
    }

    // upstream test "RemapSet: error on missing assignment"
    #[test]
    fn remapset_error_on_missing_assignment() {
        let mut set = RemapSet::EMPTY;
        assert_eq!(Err(ParseError::MissingAssignment), set.parse("ctrl"));
        assert_eq!(Err(ParseError::MissingAssignment), set.parse(""));
    }

    // upstream test "RemapSet: error on invalid modifier"
    #[test]
    fn remapset_error_on_invalid_modifier() {
        let mut set = RemapSet::EMPTY;
        assert_eq!(Err(ParseError::InvalidMod), set.parse("invalid=ctrl"));
        assert_eq!(Err(ParseError::InvalidMod), set.parse("ctrl=invalid"));
        assert_eq!(Err(ParseError::InvalidMod), set.parse("middle_ctrl=super"));
    }

    // upstream test "RemapSet: isRemapped checks mask"
    #[test]
    fn remapset_isremapped_checks_mask() {
        let mut set = RemapSet::EMPTY;
        set.parse("ctrl=super").unwrap();
        set.finalize();
        assert!(set.is_remapped(plain(false, true, false, false)));
        assert!(!set.is_remapped(plain(false, false, true, false)));
        assert!(!set.is_remapped(plain(true, false, false, false)));
    }

    // upstream test "RemapSet: clone creates independent copy"
    #[test]
    fn remapset_clone_creates_independent_copy() {
        let mut set = RemapSet::EMPTY;
        set.parse("ctrl=super").unwrap();
        set.finalize();
        let cloned = set.clone_set();
        assert!(set.equal(&cloned));
        assert!(cloned.is_remapped(plain(false, true, false, false)));
    }

    // upstream test "RemapSet: equal compares correctly"
    #[test]
    fn remapset_equal_compares_correctly() {
        let mut set1 = RemapSet::EMPTY;
        let mut set2 = RemapSet::EMPTY;
        assert!(set1.equal(&set2));
        set1.parse("ctrl=super").unwrap();
        assert!(!set1.equal(&set2));
        set2.parse("ctrl=super").unwrap();
        assert!(set1.equal(&set2));
        set1.parse("alt=shift").unwrap();
        assert!(!set1.equal(&set2));
    }

    // upstream test "RemapSet: parseCLI basic"
    #[test]
    fn remapset_parsecli_basic() {
        let mut set = RemapSet::EMPTY;
        set.parse_cli(Some("ctrl=super")).unwrap();
        assert_eq!(2, set.map.len());
    }

    // upstream test "RemapSet: parseCLI empty clears"
    #[test]
    fn remapset_parsecli_empty_clears() {
        let mut set = RemapSet::EMPTY;
        set.parse_cli(Some("ctrl=super")).unwrap();
        assert_eq!(2, set.map.len());
        set.parse_cli(Some("")).unwrap();
        assert_eq!(0, set.map.len());
    }

    // upstream test "RemapSet: parseCLI invalid"
    #[test]
    fn remapset_parsecli_invalid() {
        let mut set = RemapSet::EMPTY;
        assert_eq!(Err(ParseError::InvalidValue), set.parse_cli(Some("foo=bar")));
        assert_eq!(Err(ParseError::InvalidValue), set.parse_cli(Some("ctrl")));
    }

    // upstream test "RemapSet: parse aliased modifiers"
    #[test]
    fn remapset_parse_aliased_modifiers() {
        let mut set = RemapSet::EMPTY;
        set.parse("cmd=ctrl").unwrap();
        set.finalize();
        let left_super = m(false, false, false, true, ("super", Side::Left));
        let left_ctrl = m(false, true, false, false, ("ctrl", Side::Left));
        assert_eq!(left_ctrl, set.apply(left_super));
    }

    // upstream test "RemapSet: parse aliased modifiers command"
    #[test]
    fn remapset_parse_aliased_modifiers_command() {
        let mut set = RemapSet::EMPTY;
        set.parse("command=alt").unwrap();
        set.finalize();
        let left_super = m(false, false, false, true, ("super", Side::Left));
        let left_alt = m(false, false, true, false, ("alt", Side::Left));
        assert_eq!(left_alt, set.apply(left_super));
    }

    // upstream test "RemapSet: parse aliased modifiers opt and option"
    #[test]
    fn remapset_parse_aliased_modifiers_opt_and_option() {
        let mut set = RemapSet::EMPTY;
        set.parse("opt=super").unwrap();
        set.finalize();
        let left_alt = m(false, false, true, false, ("alt", Side::Left));
        let left_super = m(false, false, false, true, ("super", Side::Left));
        assert_eq!(left_super, set.apply(left_alt));
        set.map.clear();
        set.mask = Mask::EMPTY;
        set.parse("option=shift").unwrap();
        set.finalize();
        let left_shift = m(true, false, false, false, ("shift", Side::Left));
        assert_eq!(left_shift, set.apply(left_alt));
    }

    // upstream test "RemapSet: parse aliased modifiers control"
    #[test]
    fn remapset_parse_aliased_modifiers_control() {
        let mut set = RemapSet::EMPTY;
        set.parse("control=super").unwrap();
        set.finalize();
        let left_ctrl = m(false, true, false, false, ("ctrl", Side::Left));
        let left_super = m(false, false, false, true, ("super", Side::Left));
        assert_eq!(left_super, set.apply(left_ctrl));
    }

    // upstream test "RemapSet: parse aliased modifiers on target side"
    #[test]
    fn remapset_parse_aliased_modifiers_on_target_side() {
        let mut set = RemapSet::EMPTY;
        set.parse("alt=cmd").unwrap();
        set.finalize();
        let left_alt = m(false, false, true, false, ("alt", Side::Left));
        let left_super = m(false, false, false, true, ("super", Side::Left));
        assert_eq!(left_super, set.apply(left_alt));
    }

    // upstream test "RemapSet: formatEntry empty"
    #[test]
    fn remapset_format_entry_empty() {
        let set = RemapSet::EMPTY;
        assert_eq!("key-remap = \n", set.format_entry());
    }

    // upstream test "RemapSet: formatEntry single sided"
    #[test]
    fn remapset_format_entry_single_sided() {
        let mut set = RemapSet::EMPTY;
        set.parse("left_ctrl=super").unwrap();
        set.finalize();
        assert_eq!("key-remap = left_ctrl=left_super\n", set.format_entry());
    }

    // upstream test "RemapSet: formatEntry unsided creates two entries"
    #[test]
    fn remapset_format_entry_unsided_creates_two_entries() {
        let mut set = RemapSet::EMPTY;
        set.parse("ctrl=super").unwrap();
        set.finalize();
        let written = set.format_entry();
        assert!(written.contains("left_ctrl=left_super"));
        assert!(written.contains("right_ctrl=left_super"));
    }

    // upstream test "RemapSet: formatEntry right sided"
    #[test]
    fn remapset_format_entry_right_sided() {
        let mut set = RemapSet::EMPTY;
        set.parse("left_alt=right_ctrl").unwrap();
        set.finalize();
        assert_eq!("key-remap = left_alt=right_ctrl\n", set.format_entry());
    }
}
