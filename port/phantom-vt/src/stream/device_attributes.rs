// SPDX-License-Identifier: MIT
// Upstream: src/terminal/device_attributes.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! DA1/DA2/DA3 device attribute responses.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Req { Primary, Secondary, Tertiary }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feature {
    Columns132 = 1, Printer = 2, Regis = 3, Sixel = 4, SelectiveErase = 6,
    UserDefinedKeys = 8, NationalReplacement = 9, TechnicalCharacters = 15,
    Locator = 16, TerminalState = 17, Windowing = 18, HorizontalScrolling = 21,
    AnsiColor = 22, RectangularEditing = 28, AnsiTextLocator = 29, Clipboard = 52,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum ConformanceLevel {
    Vt100 = 1, Vt132 = 4, Vt102 = 6, Vt131 = 7, Vt125 = 12,
    Level2 = 62, Level3 = 63, Level4 = 64, Level5 = 65,
}

impl ConformanceLevel {
    pub const VT220: ConformanceLevel = ConformanceLevel::Level2;
    pub const VT420: ConformanceLevel = ConformanceLevel::Level4;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum DeviceType {
    Vt100 = 0, Vt220 = 1, Vt240 = 2, Vt330 = 18, Vt340 = 19, Vt320 = 24,
    Vt382 = 32, Vt420 = 41, Vt510 = 61, Vt520 = 64, Vt525 = 65,
}

#[derive(Debug, Clone)]
pub struct Primary {
    pub conformance_level: ConformanceLevel,
    pub features: Vec<Feature>,
}

impl Default for Primary {
    fn default() -> Self {
        Self { conformance_level: ConformanceLevel::VT220, features: vec![Feature::AnsiColor] }
    }
}
impl Primary {
    pub fn encode(&self) -> String {
        let mut out = format!("\x1b[?{}", self.conformance_level as u16);
        for f in &self.features { out.push_str(&format!(";{}", *f as u16)); }
        out.push('c');
        out
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Secondary {
    pub device_type: DeviceType,
    pub firmware_version: u16,
    pub rom_cartridge: u16,
}
impl Default for Secondary {
    fn default() -> Self { Self { device_type: DeviceType::Vt220, firmware_version: 0, rom_cartridge: 0 } }
}
impl Secondary {
    pub fn encode(&self) -> String {
        format!("\x1b[>{};{};{}c", self.device_type as u16, self.firmware_version, self.rom_cartridge)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Tertiary { pub unit_id: u32 }
impl Tertiary {
    pub fn encode(&self) -> String { format!("\x1bP!|{:08X}\x1b\\", self.unit_id) }
}

#[derive(Debug, Clone, Default)]
pub struct Attributes {
    pub primary: Primary,
    pub secondary: Secondary,
    pub tertiary: Tertiary,
}
impl Attributes {
    pub fn encode(&self, req: Req) -> String {
        match req {
            Req::Primary => self.primary.encode(),
            Req::Secondary => self.secondary.encode(),
            Req::Tertiary => self.tertiary.encode(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "primary default"
    #[test]
    fn primary_default() { assert_eq!(Primary::default().encode(), "\x1b[?62;22c"); }

    // upstream test: "primary with clipboard"
    #[test]
    fn primary_with_clipboard() {
        let p = Primary { features: vec![Feature::AnsiColor, Feature::Clipboard], ..Primary::default() };
        assert_eq!(p.encode(), "\x1b[?62;22;52c");
    }

    // upstream test: "primary with multiple features"
    #[test]
    fn primary_with_multiple_features() {
        let p = Primary {
            conformance_level: ConformanceLevel::VT420,
            features: vec![Feature::Columns132, Feature::SelectiveErase, Feature::AnsiColor],
        };
        assert_eq!(p.encode(), "\x1b[?64;1;6;22c");
    }

    // upstream test: "primary no features"
    #[test]
    fn primary_no_features() {
        let p = Primary { conformance_level: ConformanceLevel::Vt100, features: Vec::new() };
        assert_eq!(p.encode(), "\x1b[?1c");
    }

    // upstream test: "secondary default"
    #[test]
    fn secondary_default() { assert_eq!(Secondary::default().encode(), "\x1b[>1;0;0c"); }

    // upstream test: "tertiary default"
    #[test]
    fn tertiary_default() { assert_eq!(Tertiary::default().encode(), "\x1bP!|00000000\x1b\\"); }

    // upstream test: "tertiary custom unit id"
    #[test]
    fn tertiary_custom_unit_id() {
        assert_eq!(Tertiary { unit_id: 0xAABBCCDD }.encode(), "\x1bP!|AABBCCDD\x1b\\");
    }
}
