// SPDX-License-Identifier: MIT
// Upstream: src/terminal/page.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Faithful port of the self-contained `Cell` packed-bit layout and `Mask`
//! machinery from `upstream/src/terminal/page.zig` (T-132 backfill).
//!
//! Upstream `Cell` is `packed struct(u64)`. In Rust the same layout is kept as
//! a `u64` newtype with explicit shift/mask accessors (D11: packed structs ->
//! raw backing integer + accessors). No optimisation is attempted here (D8).
//! Bit offsets mirror upstream exactly:
//!   content_tag[1:0], content[25:2], style_id[41:26], wide[43:42],
//!   protected[44], hyperlink[45], semantic_content[47:46], padding[63:48].

const CONTENT_TAG_SHIFT: u32 = 0;
const CODEPOINT_SHIFT: u32 = 2;
const STYLE_ID_SHIFT: u32 = 26;
const WIDE_SHIFT: u32 = 42;
const PROTECTED_SHIFT: u32 = 44;
const HYPERLINK_SHIFT: u32 = 45;
const SEMANTIC_SHIFT: u32 = 46;

const CONTENT_TAG_MASK: u64 = 0x3;
const CODEPOINT_MASK: u64 = 0x1f_ffff; // maxInt(u21)
const STYLE_ID_MASK: u64 = 0xffff;
const WIDE_MASK: u64 = 0x3;

// Constants lifted verbatim from upstream Cell (page.zig:2713-2729).
pub const BG_TAG_BIT: u64 = 2u64 << CONTENT_TAG_SHIFT;
pub const CODEPOINT_BITS: u64 = CODEPOINT_MASK << CODEPOINT_SHIFT;
pub const WIDE_BITS: u64 = WIDE_MASK << WIDE_SHIFT;
pub const NON_EMPTY_BITS: u64 = BG_TAG_BIT | CODEPOINT_BITS | WIDE_BITS;
const ANY_GROUP_LEN: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ContentTag {
    Codepoint = 0,
    CodepointGrapheme = 1,
    BgColorPalette = 2,
    BgColorRgb = 3,
}

impl ContentTag {
    fn from_bits(bits: u64) -> Self {
        match bits & CONTENT_TAG_MASK {
            0 => ContentTag::Codepoint,
            1 => ContentTag::CodepointGrapheme,
            2 => ContentTag::BgColorPalette,
            _ => ContentTag::BgColorRgb,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Wide {
    Narrow = 0,
    Wide = 1,
    SpacerTail = 2,
    SpacerHead = 3,
}

impl Wide {
    fn from_bits(bits: u64) -> Self {
        match bits & WIDE_MASK {
            0 => Wide::Narrow,
            1 => Wide::Wide,
            2 => Wide::SpacerTail,
            _ => Wide::SpacerHead,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SemanticContent {
    Output = 0,
    Input = 1,
    Prompt = 2,
}

/// Mirrors `Cell = packed struct(u64)` (page.zig:2475). The public tuple
/// field is the raw backing value, equivalent to upstream `@bitCast(cell)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell(pub u64);

impl Cell {
    #[inline]
    pub fn bits(self) -> u64 {
        self.0
    }

    #[inline]
    pub fn isZero(self) -> bool {
        self.0 == 0
    }

    /// page.zig:2632 `Cell.init`: zero the backing value, then store the
    /// codepoint in the `codepoint` arm (content_tag `codepoint` is zero).
    #[inline]
    pub fn init(cp: u32) -> Cell {
        Cell(((cp as u64) & CODEPOINT_MASK) << CODEPOINT_SHIFT)
    }

    #[inline]
    pub fn withStyleId(mut self, id: u16) -> Cell {
        self.0 = (self.0 & !(STYLE_ID_MASK << STYLE_ID_SHIFT)) | ((id as u64) << STYLE_ID_SHIFT);
        self
    }

    #[inline]
    pub fn withWide(mut self, w: Wide) -> Cell {
        self.0 = (self.0 & !(WIDE_MASK << WIDE_SHIFT)) | ((w as u64) << WIDE_SHIFT);
        self
    }

    #[inline]
    pub fn withContentTag(mut self, tag: ContentTag) -> Cell {
        self.0 = (self.0 & !CONTENT_TAG_MASK) | (tag as u64);
        self
    }

    /// A bare content tag with no content bits (upstream `.{ .content_tag = ... }`).
    #[inline]
    pub fn tagOnly(tag: ContentTag) -> Cell {
        Cell(tag as u64)
    }

    /// A codepoint-grapheme tagged cell carrying `cp` in its codepoint arm.
    #[inline]
    pub fn graphemeWith(cp: u32) -> Cell {
        Cell(((cp as u64) & CODEPOINT_MASK) << CODEPOINT_SHIFT | ContentTag::CodepointGrapheme as u64)
    }

    /// A spacer-only cell (`wide` set, no text).
    #[inline]
    pub fn spacer(w: Wide) -> Cell {
        Cell((w as u64) << WIDE_SHIFT)
    }

    /// A styled-but-empty cell (upstream `.{ .style_id = n }`).
    #[inline]
    pub fn styled(id: u16) -> Cell {
        Cell((id as u64) << STYLE_ID_SHIFT)
    }

    /// A background-RGB cell: `bg_color_rgb` tag with r/g/b in the content.
    #[inline]
    pub fn bgRgb(r: u8, g: u8, b: u8) -> Cell {
        Cell(ContentTag::BgColorRgb as u64 | (r as u64) << 2 | (g as u64) << 10 | (b as u64) << 18)
    }

    #[inline]
    pub fn contentTag(self) -> ContentTag {
        ContentTag::from_bits(self.0 >> CONTENT_TAG_SHIFT)
    }

    #[inline]
    pub fn codepoint(self) -> u32 {
        match self.contentTag() {
            ContentTag::Codepoint | ContentTag::CodepointGrapheme => {
                ((self.0 >> CODEPOINT_SHIFT) & CODEPOINT_MASK) as u32
            }
            ContentTag::BgColorPalette | ContentTag::BgColorRgb => 0,
        }
    }

    #[inline]
    pub fn wide(self) -> Wide {
        Wide::from_bits(self.0 >> WIDE_SHIFT)
    }

    #[inline]
    pub fn semanticContent(self) -> SemanticContent {
        match (self.0 >> SEMANTIC_SHIFT) & CONTENT_TAG_MASK {
            0 => SemanticContent::Output,
            1 => SemanticContent::Input,
            _ => SemanticContent::Prompt,
        }
    }

    /// Upstream `Cell.semantic_content` field setter (page.zig:2475).
    #[inline]
    pub fn withSemanticContent(mut self, content: SemanticContent) -> Cell {
        self.0 = (self.0 & !(CONTENT_TAG_MASK << SEMANTIC_SHIFT))
            | ((content as u64) << SEMANTIC_SHIFT);
        self
    }

    // page.zig:2652 `hasText`: false for blank codepoints and bg-color cells.
    #[inline]
    pub fn hasText(self) -> bool {
        match self.contentTag() {
            ContentTag::Codepoint | ContentTag::CodepointGrapheme => self.codepoint() != 0,
            ContentTag::BgColorPalette | ContentTag::BgColorRgb => false,
        }
    }

    // page.zig:2689 `isEmpty` / 2703 `isBlank`.
    #[inline]
    pub fn isBlank(self) -> bool {
        !self.hasText() && self.wide() == Wide::Narrow
    }

    #[inline]
    pub fn isEmpty(self) -> bool {
        match self.contentTag() {
            ContentTag::Codepoint | ContentTag::CodepointGrapheme => self.isBlank(),
            ContentTag::BgColorPalette | ContentTag::BgColorRgb => false,
        }
    }

    #[inline]
    pub fn hasGrapheme(self) -> bool {
        self.contentTag() == ContentTag::CodepointGrapheme
    }

    #[inline]
    pub fn gridWidth(self) -> u8 {
        match self.wide() {
            Wide::Wide => 2,
            Wide::Narrow | Wide::SpacerHead | Wide::SpacerTail => 1,
        }
    }

    /// page.zig:2744 `hasTextAny`. The group OR fast path is kept scalar-first
    /// (D8) but with the exact same bit tests as upstream, so results match.
    pub fn hasTextAny(cells: &[Cell]) -> bool {
        let mut i = 0;
        while i + ANY_GROUP_LEN <= cells.len() {
            let mut bits = 0u64;
            for c in &cells[i..i + ANY_GROUP_LEN] {
                bits |= c.0;
            }
            if bits & CODEPOINT_BITS == 0 {
                i += ANY_GROUP_LEN;
                continue;
            }
            if bits & BG_TAG_BIT == 0 {
                return true;
            }
            for c in &cells[i..i + ANY_GROUP_LEN] {
                if c.hasText() {
                    return true;
                }
            }
            i += ANY_GROUP_LEN;
        }
        for c in &cells[i..] {
            if c.hasText() {
                return true;
            }
        }
        false
    }

    /// page.zig:2768 `isEmptyAll`, same exact bit test as upstream.
    pub fn isEmptyAll(cells: &[Cell]) -> bool {
        let mut i = 0;
        while i + ANY_GROUP_LEN <= cells.len() {
            let mut bits = 0u64;
            for c in &cells[i..i + ANY_GROUP_LEN] {
                bits |= c.0;
            }
            if bits & NON_EMPTY_BITS != 0 {
                return false;
            }
            i += ANY_GROUP_LEN;
        }
        let mut bits = 0u64;
        for c in &cells[i..] {
            bits |= c.0;
        }
        bits & NON_EMPTY_BITS == 0
    }
}

/// Faithful port of the comptime `Mask(T, fields, group_len)` factory
/// (page.zig:2869-3031). `MASK_BITS` is the precomputed `fieldMask` value and
/// `GROUP_LEN` is the upstream `group_len` parameter. Vector operations are
/// scalar-first (D8) but produce the identical results.
pub struct Mask<const MASK_BITS: u64, const GROUP_LEN: usize>;

impl<const MASK_BITS: u64, const GROUP_LEN: usize> Mask<MASK_BITS, GROUP_LEN> {
    // Upstream `M.Backing` is the u64 backing integer; used directly as u64.
    pub const group_len: usize = GROUP_LEN;
    pub const mask: u64 = MASK_BITS;

    #[inline]
    fn bits(v: Cell) -> u64 {
        v.0
    }

    /// page.zig:2898 `pattern`: masked bits with everything else zeroed.
    #[inline]
    pub fn pattern(v: Cell) -> u64 {
        Self::bits(v) & MASK_BITS
    }

    /// page.zig:2905 `strip`: complement of `pattern`.
    #[inline]
    pub fn strip(v: u64) -> u64 {
        v & !MASK_BITS
    }

    /// page.zig:2914 `match`, renamed with a raw identifier because `match`
    /// is a Rust keyword. Mirrors the vector OR-reduce exactly.
    #[inline]
    pub fn r#match(values: &[Cell], i: usize) -> bool {
        let mut or = 0u64;
        for c in &values[i..i + GROUP_LEN] {
            or |= c.0;
        }
        or & MASK_BITS == 0
    }

    #[inline]
    pub fn matchScalar(v: Cell) -> bool {
        Self::bits(v) & MASK_BITS == 0
    }

    /// page.zig:2931 `eql`: whole group matches the masked pattern.
    #[inline]
    pub fn eql(values: &[Cell], i: usize, expected: u64) -> bool {
        debug_assert_eq!(expected & !MASK_BITS, 0);
        for lane in 0..GROUP_LEN {
            if Self::pattern(values[i + lane]) != expected {
                return false;
            }
        }
        true
    }

    #[inline]
    pub fn eqlScalar(v: Cell, expected: u64) -> bool {
        Self::pattern(v) == expected
    }

    /// page.zig:2956 `eqlAny`.
    #[inline]
    pub fn eqlAny(values: &[Cell], i: usize, expected: u64) -> bool {
        for lane in 0..GROUP_LEN {
            if Self::pattern(values[i + lane]) == expected {
                return true;
            }
        }
        false
    }

    /// page.zig:2970 `eqlPrefix`: count of leading matches in the group.
    #[inline]
    pub fn eqlPrefix(values: &[Cell], i: usize, expected: u64) -> usize {
        let mut ok_bits = 0u64;
        for lane in 0..GROUP_LEN {
            if Self::pattern(values[i + lane]) == expected {
                ok_bits |= 1u64 << lane;
            }
        }
        if ok_bits == (1u64 << GROUP_LEN) - 1 {
            return GROUP_LEN;
        }
        (!ok_bits).trailing_zeros() as usize
    }

    /// page.zig:3005 `eqlEnd`: index of first non-matching value at or after i.
    pub fn eqlEnd(values: &[Cell], i: usize, expected: u64) -> usize {
        let mut end = i;
        if end < values.len() && Self::eqlScalar(values[end], expected) {
            while values.len() - end >= GROUP_LEN {
                if !Self::eql(values, end, expected) {
                    break;
                }
                end += GROUP_LEN;
            }
            end = end.max(i + 1);
            while end < values.len() && Self::eqlScalar(values[end], expected) {
                end += 1;
            }
        }
        end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "Mask" (@ c4b980bff796ec248a395241593779c5bfa08a29)
    #[test]
    fn Mask() {
        // Mask(Cell, &.{ "content_tag", "style_id" }, 4):
        //   content_tag = bits[1:0], style_id = bits[41:26].
        type M = Mask<{ (0xffffu64 << STYLE_ID_SHIFT) | CONTENT_TAG_MASK }, 4>;

        let plain = Cell::init('A' as u32);
        let styled = Cell::init('B' as u32).withStyleId(5);
        let styled2 = Cell::init('C' as u32).withStyleId(5);
        let other = Cell::init('D' as u32).withStyleId(6);

        // match: plain cells only
        {
            let mut cells = [plain, plain, plain, plain];
            assert!(M::r#match(&cells, 0));
            assert!(M::matchScalar(plain));

            cells[2] = styled;
            assert!(!M::r#match(&cells, 0));
            assert!(!M::matchScalar(styled));
        }

        // eql: runs of matching masked fields, other fields may vary
        {
            let expected = M::pattern(styled);
            let mut cells = [styled, styled2, styled, styled2];
            assert!(M::eql(&cells, 0, expected));
            assert!(M::eqlScalar(styled2, expected));

            cells[1] = other;
            assert!(!M::eql(&cells, 0, expected));
            assert!(!M::eqlScalar(other, expected));
        }

        // eqlPrefix: count of leading values matching the pattern
        {
            let expected = M::pattern(styled);
            let mut cells = [styled, styled2, other, styled];
            assert_eq!(2, M::eqlPrefix(&cells, 0, expected));

            cells[2] = styled;
            assert_eq!(4, M::eqlPrefix(&cells, 0, expected));
        }

        // eqlEnd: end of the run of matching values, across groups
        {
            let expected = M::pattern(styled);
            let mut cells = [styled2; 11];
            assert_eq!(11, M::eqlEnd(&cells, 0, expected));
            assert_eq!(11, M::eqlEnd(&cells, 3, expected));
            assert_eq!(11, M::eqlEnd(&cells, 11, expected));

            // Ends within the second group, and in the scalar tail.
            cells[6] = other;
            assert_eq!(6, M::eqlEnd(&cells, 0, expected));
            assert_eq!(6, M::eqlEnd(&cells, 6, expected));
            cells[9] = plain;
            assert_eq!(9, M::eqlEnd(&cells, 7, expected));

            // Ends at the last value of a group that ends with the values.
            cells[6] = styled2;
            cells[9] = styled2;
            cells[10] = other;
            assert_eq!(10, M::eqlEnd(&cells, 3, expected));
        }

        // eqlEnd: every length, start index, and position of the first
        // non-matching value, for a style run and for a plain (zero) run.
        {
            // `M::Backing` is u64 for every Mask instantiation.
            struct Case {
                a: Cell,
                b: Cell,
                stop: Cell,
                expected: u64,
            }

            let cases = [
                Case { a: styled, b: styled2, stop: other, expected: M::pattern(styled) },
                Case { a: styled, b: styled2, stop: plain, expected: M::pattern(styled) },
                Case { a: plain, b: Cell::init('Z' as u32), stop: styled, expected: 0 },
            ];
            let mut buf = [Cell::init(0); 3 * M::group_len + 3];
            for case in cases {
                for len in 0..buf.len() + 1 {
                    // stop == len means every value matches.
                    for stop in 0..len + 1 {
                        for i in 0..len + 1 {
                            for (j, c) in buf[0..len].iter_mut().enumerate() {
                                *c = if j == stop {
                                    case.stop
                                } else if j % 2 == 0 {
                                    case.a
                                } else {
                                    case.b
                                };
                            }

                            // Values before i are never looked at.
                            let want = if stop >= i { stop } else { len };
                            assert_eq!(want, M::eqlEnd(&buf[0..len], i, case.expected));
                        }
                    }
                }
            }
        }

        // strip: compare values while ignoring the masked fields
        {
            let styled_other = Cell::init('B' as u32).withStyleId(6);
            assert_eq!(M::strip(styled.0), M::strip(styled_other.0));
            assert_ne!(M::strip(styled.0), M::strip(styled2.0));
        }

        // eqlAny: presence of a matching value anywhere in the group
        {
            let expected = M::pattern(styled);
            let mut cells = [plain, plain, plain, plain];
            assert!(!M::eqlAny(&cells, 0, expected));

            cells[2] = styled;
            assert!(M::eqlAny(&cells, 0, expected));

            // Masked compare: same masked fields with a different
            // codepoint still matches.
            cells[2] = styled2;
            assert!(M::eqlAny(&cells, 0, expected));
        }
    }

    // upstream test: "Mask nested field path" (@ c4b980bff796ec248a395241593779c5bfa08a29)
    #[test]
    fn Mask_nested_field_path() {
        // Mask only the codepoint data bits of `content`, not the padding
        // next to it or any other field (fieldMask path "content.codepoint.data").
        // `content` sits at bit offset 2; the packed union arms and the
        // nested `data` field add zero further offset.
        type M = Mask<{ CODEPOINT_MASK << CODEPOINT_SHIFT }, 4>;

        let a = Cell::init('A' as u32);
        let b = Cell::init('A' as u32).withStyleId(5).withWide(Wide::Wide);
        let c = Cell::init('C' as u32);

        // Same codepoint matches regardless of other fields.
        let expected = M::pattern(a);
        assert!(M::eqlScalar(b, expected));
        assert!(!M::eqlScalar(c, expected));

        // The mask must cover exactly the codepoint data bits.
        let cp_offset = CODEPOINT_SHIFT;
        assert_eq!(CODEPOINT_MASK << cp_offset, M::mask);

        // Group variants
        {
            let mut cells = [a, b, a, b];
            assert!(M::eql(&cells, 0, expected));
            assert!(M::eqlAny(&cells, 0, expected));

            cells[1] = c;
            assert!(!M::eql(&cells, 0, expected));
            assert!(M::eqlAny(&cells, 0, expected));

            let none = [c, c, c, c];
            assert!(!M::eqlAny(&none, 0, expected));
        }
    }

    // upstream test: "Cell is zero by default" (@ c4b980bff796ec248a395241593779c5bfa08a29)
    #[test]
    fn Cell_is_zero_by_default() {
        let cell = Cell::init(0);
        assert_eq!(0u64, cell.0);

        // The zero value should be output type for semantic content.
        assert_eq!(SemanticContent::Output, cell.semanticContent());
    }

    // upstream test: "Cell hasTextAny and isEmptyAll match the per-cell checks"
    // (@ c4b980bff796ec248a395241593779c5bfa08a29)
    #[test]
    fn Cell_hasTextAny_and_isEmptyAll_match_the_per_cell_checks() {
        let cases = [
            Cell::init(0), // .{}
            Cell::styled(7), // styled but empty
            Cell::init('A' as u32),
            Cell::init('A' as u32).withWide(Wide::Wide),
            Cell::graphemeWith('e' as u32),
            Cell::tagOnly(ContentTag::CodepointGrapheme), // grapheme tag, no codepoint
            Cell::spacer(Wide::SpacerTail),               // not empty, no text
            Cell::spacer(Wide::SpacerHead),               // not empty, no text
            Cell::tagOnly(ContentTag::BgColorPalette),    // color bits all zero
            Cell::bgRgb(0xff, 0xff, 0xff),
            Cell((1u64 << PROTECTED_SHIFT) | (1u64 << HYPERLINK_SHIFT)), // flags only
        ];

        assert!(!Cell::hasTextAny(&[]));
        assert!(Cell::isEmptyAll(&[]));

        let mut row = [Cell::init(0); 19];
        for len in 1..row.len() + 1 {
            for i in 0..len {
                for j in 0..len {
                    for a in cases {
                        for b in cases {
                            for c in row[0..len].iter_mut() {
                                *c = Cell::init(0);
                            }
                            row[i] = a;
                            row[j] = b;

                            let mut text = false;
                            let mut empty = true;
                            for cell in &row[0..len] {
                                text = text || cell.hasText();
                                empty = empty && cell.isEmpty();
                            }
                            assert_eq!(text, Cell::hasTextAny(&row[0..len]));
                            assert_eq!(empty, Cell::isEmptyAll(&row[0..len]));
                        }
                    }
                }
            }
        }
    }
}
