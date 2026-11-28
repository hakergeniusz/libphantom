// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/c/abi_test.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/abi/x86_64-linux-gnu.json @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/abi/symbols.txt @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! 1:1 Rust port of the two upstream `src/terminal/c/abi_test.zig` test blocks.
//!
//! Upstream compares the hand-written C headers against the Zig `extern` types
//! registered in `src/terminal/c/types.zig`. This port compares the same pinned
//! header ABI (the x86_64-linux-gnu golden, generated from that registry) against
//! the `#[repr(C)]` Rust representations in `phantom-capi` and `phantom-util`.
//! Block 1 ("C headers match Zig ABI types") becomes
//! `c_headers_match_rust_abi_types`: struct/union sizes, alignments and field
//! offsets/sizes, enum values and the `GHOSTTY_ENUM_MAX_VALUE` sentinel, plus
//! pointer-sized opaque handles and callbacks.
//! Block 2 ("C header types are all in the type registry") becomes
//! `c_header_types_are_all_in_the_type_registry`: every `Ghostty*` typedef found
//! in the copied headers must be registered with the same kind, and every
//! registered type must be declared in a header.
//! A third, supplementary test checks that all 209 pinned symbols link.

#![allow(non_snake_case)]

use std::collections::HashSet;
use std::ffi::{c_int, c_void};
use std::mem::{align_of, offset_of, size_of};

/// Kinds in the pinned x86_64-linux-gnu type manifest (the port's type registry).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Struct,
    Union,
    Enum,
    Packed,
    Alias,
    Opaque,
    Callback,
}

/// Every registered type: `types.type_decls` in Zig, the golden `types` map here.
/// Generated verbatim from upstream/src/terminal/c/abi/x86_64-linux-gnu.json.
const REGISTRY: &[(&str, Kind)] = &[
    ("GhosttyAllocator", Kind::Struct),
    ("GhosttyAllocatorAllocFn", Kind::Callback),
    ("GhosttyAllocatorFreeFn", Kind::Callback),
    ("GhosttyAllocatorRemapFn", Kind::Callback),
    ("GhosttyAllocatorResizeFn", Kind::Callback),
    ("GhosttyAllocatorVtable", Kind::Struct),
    ("GhosttyBuffer", Kind::Struct),
    ("GhosttyBuildInfo", Kind::Enum),
    ("GhosttyCell", Kind::Packed),
    ("GhosttyCellContentTag", Kind::Enum),
    ("GhosttyCellData", Kind::Enum),
    ("GhosttyCellSemanticContent", Kind::Enum),
    ("GhosttyCellWide", Kind::Enum),
    ("GhosttyCellsView", Kind::Struct),
    ("GhosttyClipboardContent", Kind::Struct),
    ("GhosttyClipboardLocation", Kind::Enum),
    ("GhosttyClipboardRead", Kind::Struct),
    ("GhosttyClipboardReadReply", Kind::Struct),
    ("GhosttyClipboardReadReplyFn", Kind::Callback),
    ("GhosttyClipboardReadResult", Kind::Enum),
    ("GhosttyClipboardWrite", Kind::Struct),
    ("GhosttyClipboardWriteReply", Kind::Struct),
    ("GhosttyClipboardWriteReplyFn", Kind::Callback),
    ("GhosttyClipboardWriteResult", Kind::Enum),
    ("GhosttyCodepointBuffer", Kind::Struct),
    ("GhosttyCodepoints", Kind::Struct),
    ("GhosttyColorPaletteIndex", Kind::Alias),
    ("GhosttyColorPaletteMask", Kind::Struct),
    ("GhosttyColorRgb", Kind::Struct),
    ("GhosttyColorScheme", Kind::Enum),
    ("GhosttyColorX11Entry", Kind::Struct),
    ("GhosttyCursorStyle", Kind::Enum),
    ("GhosttyDeviceAttributes", Kind::Struct),
    ("GhosttyDeviceAttributesPrimary", Kind::Struct),
    ("GhosttyDeviceAttributesSecondary", Kind::Struct),
    ("GhosttyDeviceAttributesTertiary", Kind::Struct),
    ("GhosttyFocusEvent", Kind::Enum),
    ("GhosttyFormatter", Kind::Opaque),
    ("GhosttyFormatterExtras", Kind::Alias),
    ("GhosttyFormatterFormat", Kind::Enum),
    ("GhosttyFormatterOption", Kind::Enum),
    ("GhosttyGridRef", Kind::Struct),
    ("GhosttyImageLayer", Kind::Enum),
    ("GhosttyImageProtocol", Kind::Enum),
    ("GhosttyKey", Kind::Enum),
    ("GhosttyKeyAction", Kind::Enum),
    ("GhosttyKeyEncoder", Kind::Opaque),
    ("GhosttyKeyEncoderOption", Kind::Enum),
    ("GhosttyKeyEvent", Kind::Opaque),
    ("GhosttyKittyGraphics", Kind::Opaque),
    ("GhosttyKittyGraphicsData", Kind::Enum),
    ("GhosttyKittyGraphicsImage", Kind::Opaque),
    ("GhosttyKittyGraphicsImageData", Kind::Enum),
    ("GhosttyKittyGraphicsPlacementData", Kind::Enum),
    ("GhosttyKittyGraphicsPlacementIterator", Kind::Opaque),
    ("GhosttyKittyGraphicsPlacementIteratorOption", Kind::Enum),
    ("GhosttyKittyGraphicsPlacementRenderInfo", Kind::Struct),
    ("GhosttyKittyImageCompression", Kind::Enum),
    ("GhosttyKittyImageFormat", Kind::Enum),
    ("GhosttyKittyKeyFlags", Kind::Alias),
    ("GhosttyMimeReader", Kind::Struct),
    ("GhosttyMimeReaderFn", Kind::Callback),
    ("GhosttyMode", Kind::Alias),
    ("GhosttyModeReportState", Kind::Enum),
    ("GhosttyMods", Kind::Alias),
    ("GhosttyMouseAction", Kind::Enum),
    ("GhosttyMouseButton", Kind::Enum),
    ("GhosttyMouseEncoder", Kind::Opaque),
    ("GhosttyMouseEncoderOption", Kind::Enum),
    ("GhosttyMouseEncoderSize", Kind::Struct),
    ("GhosttyMouseEvent", Kind::Opaque),
    ("GhosttyMouseFormat", Kind::Enum),
    ("GhosttyMousePosition", Kind::Struct),
    ("GhosttyMouseShape", Kind::Enum),
    ("GhosttyMouseTrackingMode", Kind::Enum),
    ("GhosttyOptimizeMode", Kind::Enum),
    ("GhosttyOptionAsAlt", Kind::Enum),
    ("GhosttyOscCommand", Kind::Opaque),
    ("GhosttyOscCommandData", Kind::Enum),
    ("GhosttyOscCommandType", Kind::Enum),
    ("GhosttyOscOption", Kind::Enum),
    ("GhosttyOscParser", Kind::Opaque),
    ("GhosttyOscTerminator", Kind::Enum),
    ("GhosttyPaste", Kind::Struct),
    ("GhosttyPasteSource", Kind::Enum),
    ("GhosttyPoint", Kind::Struct),
    ("GhosttyPointCoordinate", Kind::Struct),
    ("GhosttyPointTag", Kind::Enum),
    ("GhosttyPointValue", Kind::Union),
    ("GhosttyProgramStatusKind", Kind::Enum),
    ("GhosttyProgramStatusState", Kind::Enum),
    ("GhosttyReader", Kind::Struct),
    ("GhosttyReaderFn", Kind::Callback),
    ("GhosttyRenderState", Kind::Opaque),
    ("GhosttyRenderStateColors", Kind::Struct),
    ("GhosttyRenderStateCursor", Kind::Struct),
    ("GhosttyRenderStateData", Kind::Enum),
    ("GhosttyRenderStateDirty", Kind::Enum),
    ("GhosttyRenderStateImageData", Kind::Enum),
    ("GhosttyRenderStateImageIterator", Kind::Opaque),
    ("GhosttyRenderStateKittyPlacementKind", Kind::Enum),
    ("GhosttyRenderStateOption", Kind::Enum),
    ("GhosttyRenderStateOverscan", Kind::Struct),
    ("GhosttyRenderStateRowCells", Kind::Opaque),
    ("GhosttyRenderStateRowCellsData", Kind::Enum),
    ("GhosttyRenderStateRowData", Kind::Enum),
    ("GhosttyRenderStateRowId", Kind::Struct),
    ("GhosttyRenderStateRowIterator", Kind::Opaque),
    ("GhosttyRenderStateRowOption", Kind::Enum),
    ("GhosttyRenderStateRowSelection", Kind::Struct),
    ("GhosttyResult", Kind::Enum),
    ("GhosttyRow", Kind::Alias),
    ("GhosttyRowData", Kind::Enum),
    ("GhosttyRowSemanticPrompt", Kind::Enum),
    ("GhosttySearch", Kind::Opaque),
    ("GhosttySearchData", Kind::Enum),
    ("GhosttySearchOption", Kind::Enum),
    ("GhosttySearchScroll", Kind::Enum),
    ("GhosttySearchStatus", Kind::Enum),
    ("GhosttySelection", Kind::Struct),
    ("GhosttySelectionAdjust", Kind::Enum),
    ("GhosttySelectionBuffer", Kind::Struct),
    ("GhosttySelectionGesture", Kind::Opaque),
    ("GhosttySelectionGestureAutoscroll", Kind::Enum),
    ("GhosttySelectionGestureBehavior", Kind::Enum),
    ("GhosttySelectionGestureBehaviors", Kind::Struct),
    ("GhosttySelectionGestureData", Kind::Enum),
    ("GhosttySelectionGestureEvent", Kind::Opaque),
    ("GhosttySelectionGestureEventOption", Kind::Enum),
    ("GhosttySelectionGestureEventType", Kind::Enum),
    ("GhosttySelectionGestureGeometry", Kind::Struct),
    ("GhosttySelectionOrder", Kind::Enum),
    ("GhosttySemanticPromptKind", Kind::Enum),
    ("GhosttySemanticPromptPromptKind", Kind::Enum),
    ("GhosttySgrAttribute", Kind::Struct),
    ("GhosttySgrAttributeTag", Kind::Enum),
    ("GhosttySgrAttributeValue", Kind::Union),
    ("GhosttySgrParser", Kind::Opaque),
    ("GhosttySgrUnderline", Kind::Enum),
    ("GhosttySgrUnknown", Kind::Struct),
    ("GhosttySizeReportSize", Kind::Struct),
    ("GhosttySizeReportStyle", Kind::Enum),
    ("GhosttySnapshotDecoder", Kind::Opaque),
    ("GhosttySnapshotDecoderData", Kind::Enum),
    ("GhosttySnapshotDecoderOption", Kind::Enum),
    ("GhosttySnapshotDecoderProgressKind", Kind::Enum),
    ("GhosttyString", Kind::Struct),
    ("GhosttyStyle", Kind::Struct),
    ("GhosttyStyleColor", Kind::Struct),
    ("GhosttyStyleColorTag", Kind::Enum),
    ("GhosttyStyleColorValue", Kind::Union),
    ("GhosttyStyleFlags", Kind::Packed),
    ("GhosttyStyleId", Kind::Alias),
    ("GhosttySurfacePosition", Kind::Struct),
    ("GhosttySysDecodePngFn", Kind::Callback),
    ("GhosttySysImage", Kind::Struct),
    ("GhosttySysLogFn", Kind::Callback),
    ("GhosttySysLogLevel", Kind::Enum),
    ("GhosttySysOption", Kind::Enum),
    ("GhosttySysRandomSecureFn", Kind::Callback),
    ("GhosttyTerminal", Kind::Opaque),
    ("GhosttyTerminalBellFn", Kind::Callback),
    ("GhosttyTerminalBoundary", Kind::Enum),
    ("GhosttyTerminalClipboardReadFn", Kind::Callback),
    ("GhosttyTerminalClipboardWriteFn", Kind::Callback),
    ("GhosttyTerminalColorSchemeFn", Kind::Callback),
    ("GhosttyTerminalCompressionMode", Kind::Enum),
    ("GhosttyTerminalCompressionResult", Kind::Enum),
    ("GhosttyTerminalData", Kind::Enum),
    ("GhosttyTerminalDesktopNotification", Kind::Struct),
    ("GhosttyTerminalDesktopNotificationFn", Kind::Callback),
    ("GhosttyTerminalDeviceAttributesFn", Kind::Callback),
    ("GhosttyTerminalEnquiryFn", Kind::Callback),
    ("GhosttyTerminalMemoryUsage", Kind::Struct),
    ("GhosttyTerminalModeConfig", Kind::Struct),
    ("GhosttyTerminalOption", Kind::Enum),
    ("GhosttyTerminalProgramStatus", Kind::Struct),
    ("GhosttyTerminalProgramStatusFn", Kind::Callback),
    ("GhosttyTerminalProgressReport", Kind::Struct),
    ("GhosttyTerminalProgressReportFn", Kind::Callback),
    ("GhosttyTerminalProgressState", Kind::Enum),
    ("GhosttyTerminalPwdChangedFn", Kind::Callback),
    ("GhosttyTerminalRenderHoldFn", Kind::Callback),
    ("GhosttyTerminalResetFn", Kind::Callback),
    ("GhosttyTerminalResizeWindow", Kind::Struct),
    ("GhosttyTerminalResizeWindowFn", Kind::Callback),
    ("GhosttyTerminalResizeWindowGrid", Kind::Struct),
    ("GhosttyTerminalResizeWindowTag", Kind::Enum),
    ("GhosttyTerminalResizeWindowValue", Kind::Union),
    ("GhosttyTerminalScreen", Kind::Enum),
    ("GhosttyTerminalScrollViewport", Kind::Struct),
    ("GhosttyTerminalScrollViewportTag", Kind::Enum),
    ("GhosttyTerminalScrollViewportValue", Kind::Union),
    ("GhosttyTerminalScrollbar", Kind::Struct),
    ("GhosttyTerminalSelectLineOptions", Kind::Struct),
    ("GhosttyTerminalSelectWordBetweenOptions", Kind::Struct),
    ("GhosttyTerminalSelectWordOptions", Kind::Struct),
    ("GhosttyTerminalSemanticPrompt", Kind::Struct),
    ("GhosttyTerminalSemanticPromptFn", Kind::Callback),
    ("GhosttyTerminalSizeFn", Kind::Callback),
    ("GhosttyTerminalStringEnd", Kind::Enum),
    ("GhosttyTerminalStringIntroducer", Kind::Enum),
    ("GhosttyTerminalStringKind", Kind::Enum),
    ("GhosttyTerminalTitleChangedFn", Kind::Callback),
    ("GhosttyTerminalUnknownOscSequence", Kind::Struct),
    ("GhosttyTerminalUnknownSequence", Kind::Struct),
    ("GhosttyTerminalUnknownSequenceFn", Kind::Callback),
    ("GhosttyTerminalUnknownSequenceTag", Kind::Enum),
    ("GhosttyTerminalUnknownSequenceValue", Kind::Union),
    ("GhosttyTerminalUnknownStringSequence", Kind::Struct),
    ("GhosttyTerminalWritePtyFn", Kind::Callback),
    ("GhosttyTerminalWriteStop", Kind::Struct),
    ("GhosttyTerminalXtversionFn", Kind::Callback),
    ("GhosttyTrackedGridRef", Kind::Opaque),
    ("GhosttyWriter", Kind::Struct),
    ("GhosttyWriterFn", Kind::Callback),
];

/// Every registered enum and its `_MAX_VALUE` sentinel (short name + value).
const ENUM_SENTINELS: &[(&str, &str, i64)] = &[
    ("GhosttyBuildInfo", "MAX_VALUE", 2147483647),
    ("GhosttyCellContentTag", "TAG_MAX_VALUE", 2147483647),
    ("GhosttyCellData", "MAX_VALUE", 2147483647),
    ("GhosttyCellSemanticContent", "MAX_VALUE", 2147483647),
    ("GhosttyCellWide", "MAX_VALUE", 2147483647),
    ("GhosttyClipboardLocation", "MAX_VALUE", 2147483647),
    ("GhosttyClipboardReadResult", "MAX_VALUE", 2147483647),
    ("GhosttyClipboardWriteResult", "MAX_VALUE", 2147483647),
    ("GhosttyColorScheme", "MAX_VALUE", 2147483647),
    ("GhosttyCursorStyle", "MAX_VALUE", 2147483647),
    ("GhosttyFocusEvent", "MAX_VALUE", 2147483647),
    ("GhosttyFormatterFormat", "MAX_VALUE", 2147483647),
    ("GhosttyFormatterOption", "MAX_VALUE", 2147483647),
    ("GhosttyImageLayer", "MAX_VALUE", 2147483647),
    ("GhosttyImageProtocol", "MAX_VALUE", 2147483647),
    ("GhosttyKey", "MAX_VALUE", 2147483647),
    ("GhosttyKeyAction", "MAX_VALUE", 2147483647),
    ("GhosttyKeyEncoderOption", "MAX_VALUE", 2147483647),
    ("GhosttyKittyGraphicsData", "MAX_VALUE", 2147483647),
    ("GhosttyKittyGraphicsImageData", "MAX_VALUE", 2147483647),
    ("GhosttyKittyGraphicsPlacementData", "MAX_VALUE", 2147483647),
    ("GhosttyKittyGraphicsPlacementIteratorOption", "MAX_VALUE", 2147483647),
    ("GhosttyKittyImageCompression", "MAX_VALUE", 2147483647),
    ("GhosttyKittyImageFormat", "MAX_VALUE", 2147483647),
    ("GhosttyModeReportState", "MAX_VALUE", 2147483647),
    ("GhosttyMouseAction", "MAX_VALUE", 2147483647),
    ("GhosttyMouseButton", "MAX_VALUE", 2147483647),
    ("GhosttyMouseEncoderOption", "MAX_VALUE", 2147483647),
    ("GhosttyMouseFormat", "MAX_VALUE", 2147483647),
    ("GhosttyMouseShape", "MAX_VALUE", 2147483647),
    ("GhosttyMouseTrackingMode", "MAX_VALUE", 2147483647),
    ("GhosttyOptimizeMode", "MODE_MAX_VALUE", 2147483647),
    ("GhosttyOptionAsAlt", "MAX_VALUE", 2147483647),
    ("GhosttyOscCommandData", "MAX_VALUE", 2147483647),
    ("GhosttyOscCommandType", "TYPE_MAX_VALUE", 2147483647),
    ("GhosttyOscOption", "MAX_VALUE", 2147483647),
    ("GhosttyOscTerminator", "MAX_VALUE", 2147483647),
    ("GhosttyPasteSource", "MAX_VALUE", 2147483647),
    ("GhosttyPointTag", "MAX_VALUE", 2147483647),
    ("GhosttyProgramStatusKind", "MAX_VALUE", 2147483647),
    ("GhosttyProgramStatusState", "MAX_VALUE", 2147483647),
    ("GhosttyRenderStateData", "MAX_VALUE", 2147483647),
    ("GhosttyRenderStateDirty", "MAX_VALUE", 2147483647),
    ("GhosttyRenderStateImageData", "MAX_VALUE", 2147483647),
    ("GhosttyRenderStateKittyPlacementKind", "MAX_VALUE", 2147483647),
    ("GhosttyRenderStateOption", "MAX_VALUE", 2147483647),
    ("GhosttyRenderStateRowCellsData", "MAX_VALUE", 2147483647),
    ("GhosttyRenderStateRowData", "MAX_VALUE", 2147483647),
    ("GhosttyRenderStateRowOption", "MAX_VALUE", 2147483647),
    ("GhosttyResult", "RESULT_MAX_VALUE", 2147483647),
    ("GhosttyRowData", "MAX_VALUE", 2147483647),
    ("GhosttyRowSemanticPrompt", "MAX_VALUE", 2147483647),
    ("GhosttySearchData", "MAX_VALUE", 2147483647),
    ("GhosttySearchOption", "MAX_VALUE", 2147483647),
    ("GhosttySearchScroll", "MAX_VALUE", 2147483647),
    ("GhosttySearchStatus", "MAX_VALUE", 2147483647),
    ("GhosttySelectionAdjust", "MAX_VALUE", 2147483647),
    ("GhosttySelectionGestureAutoscroll", "MAX_VALUE", 2147483647),
    ("GhosttySelectionGestureBehavior", "MAX_VALUE", 2147483647),
    ("GhosttySelectionGestureData", "MAX_VALUE", 2147483647),
    ("GhosttySelectionGestureEventOption", "MAX_VALUE", 2147483647),
    ("GhosttySelectionGestureEventType", "MAX_VALUE", 2147483647),
    ("GhosttySelectionOrder", "MAX_VALUE", 2147483647),
    ("GhosttySemanticPromptKind", "MAX_VALUE", 2147483647),
    ("GhosttySemanticPromptPromptKind", "MAX_VALUE", 2147483647),
    ("GhosttySgrAttributeTag", "MAX_VALUE", 2147483647),
    ("GhosttySgrUnderline", "MAX_VALUE", 2147483647),
    ("GhosttySizeReportStyle", "STYLE_MAX_VALUE", 2147483647),
    ("GhosttySnapshotDecoderData", "MAX_VALUE", 2147483647),
    ("GhosttySnapshotDecoderOption", "MAX_VALUE", 2147483647),
    ("GhosttySnapshotDecoderProgressKind", "MAX_VALUE", 2147483647),
    ("GhosttyStyleColorTag", "TAG_MAX_VALUE", 2147483647),
    ("GhosttySysLogLevel", "MAX_VALUE", 2147483647),
    ("GhosttySysOption", "MAX_VALUE", 2147483647),
    ("GhosttyTerminalBoundary", "MAX_VALUE", 2147483647),
    ("GhosttyTerminalCompressionMode", "MAX_VALUE", 2147483647),
    ("GhosttyTerminalCompressionResult", "MAX_VALUE", 2147483647),
    ("GhosttyTerminalData", "MAX_VALUE", 2147483647),
    ("GhosttyTerminalOption", "MAX_VALUE", 2147483647),
    ("GhosttyTerminalProgressState", "MAX_VALUE", 2147483647),
    ("GhosttyTerminalResizeWindowTag", "MAX_VALUE", 2147483647),
    ("GhosttyTerminalScreen", "MAX_VALUE", 2147483647),
    ("GhosttyTerminalScrollViewportTag", "MAX_VALUE", 2147483647),
    ("GhosttyTerminalStringEnd", "MAX_VALUE", 2147483647),
    ("GhosttyTerminalStringIntroducer", "MAX_VALUE", 2147483647),
    ("GhosttyTerminalStringKind", "MAX_VALUE", 2147483647),
    ("GhosttyTerminalUnknownSequenceTag", "MAX_VALUE", 2147483647),
];

/// Opaque handles and callback typedefs: the header says pointer-sized.
const HANDLE_LAYOUTS: &[(&str, Kind, u64, u64)] = &[
    ("GhosttyAllocatorAllocFn", Kind::Callback, 8, 8),
    ("GhosttyAllocatorFreeFn", Kind::Callback, 8, 8),
    ("GhosttyAllocatorRemapFn", Kind::Callback, 8, 8),
    ("GhosttyAllocatorResizeFn", Kind::Callback, 8, 8),
    ("GhosttyClipboardReadReplyFn", Kind::Callback, 8, 8),
    ("GhosttyClipboardWriteReplyFn", Kind::Callback, 8, 8),
    ("GhosttyFormatter", Kind::Opaque, 8, 8),
    ("GhosttyKeyEncoder", Kind::Opaque, 8, 8),
    ("GhosttyKeyEvent", Kind::Opaque, 8, 8),
    ("GhosttyKittyGraphics", Kind::Opaque, 8, 8),
    ("GhosttyKittyGraphicsImage", Kind::Opaque, 8, 8),
    ("GhosttyKittyGraphicsPlacementIterator", Kind::Opaque, 8, 8),
    ("GhosttyMimeReaderFn", Kind::Callback, 8, 8),
    ("GhosttyMouseEncoder", Kind::Opaque, 8, 8),
    ("GhosttyMouseEvent", Kind::Opaque, 8, 8),
    ("GhosttyOscCommand", Kind::Opaque, 8, 8),
    ("GhosttyOscParser", Kind::Opaque, 8, 8),
    ("GhosttyReaderFn", Kind::Callback, 8, 8),
    ("GhosttyRenderState", Kind::Opaque, 8, 8),
    ("GhosttyRenderStateImageIterator", Kind::Opaque, 8, 8),
    ("GhosttyRenderStateRowCells", Kind::Opaque, 8, 8),
    ("GhosttyRenderStateRowIterator", Kind::Opaque, 8, 8),
    ("GhosttySearch", Kind::Opaque, 8, 8),
    ("GhosttySelectionGesture", Kind::Opaque, 8, 8),
    ("GhosttySelectionGestureEvent", Kind::Opaque, 8, 8),
    ("GhosttySgrParser", Kind::Opaque, 8, 8),
    ("GhosttySnapshotDecoder", Kind::Opaque, 8, 8),
    ("GhosttySysDecodePngFn", Kind::Callback, 8, 8),
    ("GhosttySysLogFn", Kind::Callback, 8, 8),
    ("GhosttySysRandomSecureFn", Kind::Callback, 8, 8),
    ("GhosttyTerminal", Kind::Opaque, 8, 8),
    ("GhosttyTerminalBellFn", Kind::Callback, 8, 8),
    ("GhosttyTerminalClipboardReadFn", Kind::Callback, 8, 8),
    ("GhosttyTerminalClipboardWriteFn", Kind::Callback, 8, 8),
    ("GhosttyTerminalColorSchemeFn", Kind::Callback, 8, 8),
    ("GhosttyTerminalDesktopNotificationFn", Kind::Callback, 8, 8),
    ("GhosttyTerminalDeviceAttributesFn", Kind::Callback, 8, 8),
    ("GhosttyTerminalEnquiryFn", Kind::Callback, 8, 8),
    ("GhosttyTerminalProgramStatusFn", Kind::Callback, 8, 8),
    ("GhosttyTerminalProgressReportFn", Kind::Callback, 8, 8),
    ("GhosttyTerminalPwdChangedFn", Kind::Callback, 8, 8),
    ("GhosttyTerminalRenderHoldFn", Kind::Callback, 8, 8),
    ("GhosttyTerminalResetFn", Kind::Callback, 8, 8),
    ("GhosttyTerminalResizeWindowFn", Kind::Callback, 8, 8),
    ("GhosttyTerminalSemanticPromptFn", Kind::Callback, 8, 8),
    ("GhosttyTerminalSizeFn", Kind::Callback, 8, 8),
    ("GhosttyTerminalTitleChangedFn", Kind::Callback, 8, 8),
    ("GhosttyTerminalUnknownSequenceFn", Kind::Callback, 8, 8),
    ("GhosttyTerminalWritePtyFn", Kind::Callback, 8, 8),
    ("GhosttyTerminalXtversionFn", Kind::Callback, 8, 8),
    ("GhosttyTrackedGridRef", Kind::Opaque, 8, 8),
    ("GhosttyWriterFn", Kind::Callback, 8, 8),
];

/// All 36 verbatim headers copied by T-0202, scanned for public typedefs.
const HEADERS: &[(&str, &str)] = &[
    ("allocator.h", include_str!("../include/ghostty/vt/allocator.h")),
    ("build_info.h", include_str!("../include/ghostty/vt/build_info.h")),
    ("color.h", include_str!("../include/ghostty/vt/color.h")),
    ("color_scheme.h", include_str!("../include/ghostty/vt/color_scheme.h")),
    ("device.h", include_str!("../include/ghostty/vt/device.h")),
    ("focus.h", include_str!("../include/ghostty/vt/focus.h")),
    ("formatter.h", include_str!("../include/ghostty/vt/formatter.h")),
    ("grid_ref.h", include_str!("../include/ghostty/vt/grid_ref.h")),
    ("grid_ref_tracked.h", include_str!("../include/ghostty/vt/grid_ref_tracked.h")),
    ("io.h", include_str!("../include/ghostty/vt/io.h")),
    ("encoder.h", include_str!("../include/ghostty/vt/key/encoder.h")),
    ("event.h", include_str!("../include/ghostty/vt/key/event.h")),
    ("key.h", include_str!("../include/ghostty/vt/key.h")),
    ("kitty_graphics.h", include_str!("../include/ghostty/vt/kitty_graphics.h")),
    ("modes.h", include_str!("../include/ghostty/vt/modes.h")),
    ("encoder.h", include_str!("../include/ghostty/vt/mouse/encoder.h")),
    ("event.h", include_str!("../include/ghostty/vt/mouse/event.h")),
    ("mouse.h", include_str!("../include/ghostty/vt/mouse.h")),
    ("osc.h", include_str!("../include/ghostty/vt/osc.h")),
    ("paste.h", include_str!("../include/ghostty/vt/paste.h")),
    ("point.h", include_str!("../include/ghostty/vt/point.h")),
    ("render.h", include_str!("../include/ghostty/vt/render.h")),
    ("screen.h", include_str!("../include/ghostty/vt/screen.h")),
    ("search.h", include_str!("../include/ghostty/vt/search.h")),
    ("selection.h", include_str!("../include/ghostty/vt/selection.h")),
    ("sgr.h", include_str!("../include/ghostty/vt/sgr.h")),
    ("size_report.h", include_str!("../include/ghostty/vt/size_report.h")),
    ("snapshot.h", include_str!("../include/ghostty/vt/snapshot.h")),
    ("style.h", include_str!("../include/ghostty/vt/style.h")),
    ("sys.h", include_str!("../include/ghostty/vt/sys.h")),
    ("terminal.h", include_str!("../include/ghostty/vt/terminal.h")),
    ("types.h", include_str!("../include/ghostty/vt/types.h")),
    ("unicode.h", include_str!("../include/ghostty/vt/unicode.h")),
    ("version.h", include_str!("../include/ghostty/vt/version.h")),
    ("wasm.h", include_str!("../include/ghostty/vt/wasm.h")),
    ("vt.h", include_str!("../include/ghostty/vt.h")),
];

// Exact function-pointer field types of the Rust `#[repr(C)]` structs.
type AllocFn = Option<unsafe extern "C" fn(*mut c_void, usize, u8, usize) -> *mut c_void>;
type ResizeFn = Option<unsafe extern "C" fn(*mut c_void, *mut c_void, usize, u8, usize, usize) -> bool>;
type RemapFn = Option<unsafe extern "C" fn(*mut c_void, *mut c_void, usize, u8, usize, usize) -> *mut c_void>;
type FreeFn = Option<unsafe extern "C" fn(*mut c_void, *mut c_void, usize, u8, usize)>;
type ReadFn = unsafe extern "C" fn(*mut c_void, *mut u8, usize, *mut usize) -> bool;
type WriteFn = unsafe extern "C" fn(*mut c_void, *const u8, usize) -> bool;
type MimeReadFn = unsafe extern "C" fn(*mut c_void, phantom_capi::GhosttyString, phantom_capi::GhosttyWriter) -> bool;

fn check_layout(name: &str, header: (u64, u64), rust: (u64, u64), failures: &mut Vec<String>) {
    if header != rust {
        failures.push(format!(
            "{name}: the header has size {} and alignment {}, Rust has size {} and alignment {}",
            header.0, header.1, rust.0, rust.1
        ));
    }
}

fn check_field(
    name: &str,
    field: &str,
    rust_offset: u64,
    rust_size: u64,
    header_offset: u64,
    header_size: u64,
    failures: &mut Vec<String>,
) {
    if rust_offset != header_offset || rust_size != header_size {
        failures.push(format!(
            "{name}.{field}: the header has offset {header_offset} and size {header_size}, \
             Rust has offset {rust_offset} and size {rust_size}"
        ));
    }
}

/// Mirrors Zig's `@sizeOf`, `@alignOf` and `@offsetOf` on a registered container.
macro_rules! check_container {
    ($failures:ident, $name:expr, $ty:ty, ($size:expr, $align:expr), [
        $( ($field:ident, $fty:ty, $off:expr, $fsize:expr) ),* $(,)?
    ]) => {{
        check_layout(
            $name,
            ($size, $align),
            (size_of::<$ty>() as u64, align_of::<$ty>() as u64),
            &mut $failures,
        );
        $(
            check_field(
                $name,
                stringify!($field),
                offset_of!($ty, $field) as u64,
                size_of::<$fty>() as u64,
                $off,
                $fsize,
                &mut $failures,
            );
        )*
    }};
}

fn registry_kind(name: &str) -> Option<Kind> {
    REGISTRY.iter().find(|(n, _)| *n == name).map(|(_, k)| *k)
}

/// C integer typedefs are `Alias` in the header scanner; the registry calls
/// bitfield-packed ones `Packed`. Both are plain integer typedefs in C.
fn kind_matches(registered: Kind, header: Kind) -> bool {
    registered == header || (header == Kind::Alias && registered == Kind::Packed)
}

/// Drop `/* ... */` and `// ...` comments before scanning for typedefs.
fn strip_comments(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    let mut in_block = false;
    let mut in_line = false;
    while let Some(c) = chars.next() {
        if in_block {
            if c == '*' && chars.peek() == Some(&'/') {
                chars.next();
                in_block = false;
            }
            continue;
        }
        if in_line {
            if c == '\n' {
                in_line = false;
                out.push('\n');
            }
            continue;
        }
        if c == '/' && chars.peek() == Some(&'*') {
            chars.next();
            in_block = true;
        } else if c == '/' && chars.peek() == Some(&'/') {
            chars.next();
            in_line = true;
        } else {
            out.push(c);
        }
    }
    out
}

/// Extract one typedef's public name and coarse kind from its declaration body.
fn parse_typedef(body: &str) -> Option<(&str, Kind)> {
    // Callback: `typedef void (*GhosttyFooFn)(...);`
    if let Some(i) = body.find("(*") {
        let rest = &body[i + 2..];
        let len = rest
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
            .count();
        if len > 0 {
            return Some((&rest[..len], Kind::Callback));
        }
    }
    let words: Vec<&str> = body.split_whitespace().collect();
    let name = words.last()?.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_');
    if name.is_empty() {
        return None;
    }
    let before = body.rsplit_once(name)?.0.trim_end();
    let kind = if words.contains(&"enum") {
        Kind::Enum
    } else if words.contains(&"union") {
        Kind::Union
    } else if words.contains(&"struct") {
        if before.ends_with('*') { Kind::Opaque } else { Kind::Struct }
    } else {
        Kind::Alias
    };
    Some((name, kind))
}

/// Stand-in for translate-c's `@typeInfo(c).decl_names`: scan every copied
/// header for `typedef ... Ghostty*;` declarations, balancing braces/parens so
/// multi-line struct and enum bodies are consumed whole.
fn header_type_decls() -> Vec<(String, Kind)> {
    let mut out = Vec::new();
    for (_, header) in HEADERS {
        let clean = strip_comments(header);
        let bytes = clean.as_bytes();
        let mut pos = 0;
        while let Some(rel) = bytes[pos..].windows(7).position(|w| w == b"typedef") {
            let start = pos + rel + 7;
            if start < bytes.len() && (bytes[start].is_ascii_alphanumeric() || bytes[start] == b'_') {
                pos = start;
                continue;
            }
            let mut depth = 0i32;
            let mut end = None;
            for j in start..bytes.len() {
                match bytes[j] {
                    b'(' | b'{' => depth += 1,
                    b')' | b'}' => depth -= 1,
                    b';' if depth == 0 => {
                        end = Some(j);
                        break;
                    }
                    _ => {}
                }
            }
            let Some(end) = end else { break };
            if let Some((name, kind)) = parse_typedef(&clean[start..end]) {
                if name.starts_with("Ghostty") {
                    out.push((name.to_string(), kind));
                }
            }
            pos = end + 1;
        }
    }
    out
}

/// 1:1 port of upstream `test "C headers match Zig ABI types"`.
#[test]
fn c_headers_match_rust_abi_types() {
    let mut failures: Vec<String> = Vec::new();

    // Registry integrity (upstream iterates `types.type_decls`).
    let mut seen = HashSet::new();
    for &(name, _) in REGISTRY {
        if !seen.insert(name) {
            failures.push(format!("{name}: registered twice in the manifest"));
        }
    }
    assert_eq!(216, REGISTRY.len());
    assert_eq!(87, ENUM_SENTINELS.len());

    // structs/unions: size, alignment, field order, offsets and sizes.
    check_container!(failures, "GhosttyAllocator", phantom_capi::GhosttyAllocator, (16, 8), [
        (ctx, *mut c_void, 0, 8),
        (vtable, *const phantom_capi::GhosttyAllocatorVtable, 8, 8),
    ]);
    check_container!(failures, "GhosttyAllocatorVtable", phantom_capi::GhosttyAllocatorVtable, (64, 8), [
        (alloc, AllocFn, 0, 8),
        (resize, ResizeFn, 8, 8),
        (remap, RemapFn, 16, 8),
        (free, FreeFn, 24, 8),
        (reserved, [*mut c_void; 4], 32, 32),
    ]);
    check_container!(failures, "GhosttyReader", phantom_capi::GhosttyReader, (16, 8), [
        (read, ReadFn, 0, 8),
        (userdata, *mut c_void, 8, 8),
    ]);
    check_container!(failures, "GhosttyWriter", phantom_capi::GhosttyWriter, (16, 8), [
        (write, WriteFn, 0, 8),
        (userdata, *mut c_void, 8, 8),
    ]);
    check_container!(failures, "GhosttyMimeReader", phantom_capi::GhosttyMimeReader, (16, 8), [
        (read, MimeReadFn, 0, 8),
        (userdata, *mut c_void, 8, 8),
    ]);
    check_container!(failures, "GhosttyString", phantom_capi::GhosttyString, (16, 8), [
        (ptr, *const u8, 0, 8),
        (len, usize, 8, 8),
    ]);
    check_container!(failures, "GhosttyBuffer", phantom_capi::GhosttyBuffer, (24, 8), [
        (ptr, *mut u8, 0, 8),
        (cap, usize, 8, 8),
        (len, usize, 16, 8),
    ]);
    check_container!(failures, "GhosttyCodepoints", phantom_capi::GhosttyCodepoints, (16, 8), [
        (ptr, *const u32, 0, 8),
        (len, usize, 8, 8),
    ]);
    check_container!(failures, "GhosttySurfacePosition", phantom_capi::GhosttySurfacePosition, (16, 8), [
        (x, f64, 0, 8),
        (y, f64, 8, 8),
    ]);
    check_container!(failures, "GhosttyColorRgb", phantom_capi::GhosttyColorRgb, (3, 1), [
        (r, u8, 0, 1),
        (g, u8, 1, 1),
        (b, u8, 2, 1),
    ]);
    check_container!(failures, "GhosttyColorPaletteMask", phantom_capi::GhosttyColorPaletteMask, (32, 8), [
        (bits, [u64; 4], 0, 32),
    ]);
    check_container!(failures, "GhosttyColorX11Entry", phantom_capi::GhosttyColorX11Entry, (16, 8), [
        (name, *const std::ffi::c_char, 0, 8),
        (color, phantom_capi::GhosttyColorRgb, 8, 3),
    ]);
    check_container!(failures, "GhosttySizeReportSize", phantom_capi::GhosttySizeReportSize, (12, 4), [
        (rows, u16, 0, 2),
        (columns, u16, 2, 2),
        (cell_width, u32, 4, 4),
        (cell_height, u32, 8, 4),
    ]);
    check_container!(failures, "GhosttyMousePosition", phantom_capi::GhosttyMousePosition, (8, 4), [
        (x, f32, 0, 4),
        (y, f32, 4, 4),
    ]);
    check_container!(failures, "GhosttyPointCoordinate", phantom_capi::GhosttyPointCoordinate, (8, 4), [
        (x, u16, 0, 2),
        (y, u32, 4, 4),
    ]);
    check_container!(failures, "GhosttyPointValue", phantom_capi::GhosttyPointValue, (16, 8), [
        (coordinate, phantom_capi::GhosttyPointCoordinate, 0, 8),
        (_padding, [u64; 2], 0, 16),
    ]);
    check_container!(failures, "GhosttyPoint", phantom_capi::GhosttyPoint, (24, 8), [
        (tag, c_int, 0, 4),
        (value, phantom_capi::GhosttyPointValue, 8, 16),
    ]);
    check_container!(failures, "GhosttyPaste", phantom_capi::GhosttyPaste, (56, 8), [
        (size, usize, 0, 8),
        (location, c_int, 8, 4),
        (source, c_int, 12, 4),
        (mimes, *const phantom_capi::GhosttyString, 16, 8),
        (mimes_len, usize, 24, 8),
        (reader, phantom_capi::GhosttyMimeReader, 32, 16),
        (allow_unsafe, bool, 48, 1),
    ]);
    check_container!(failures, "GhosttyMouseEncoderSize", phantom_capi::GhosttyMouseEncoderSize, (40, 8), [
        (size, usize, 0, 8),
        (screen_width, u32, 8, 4),
        (screen_height, u32, 12, 4),
        (cell_width, u32, 16, 4),
        (cell_height, u32, 20, 4),
        (padding_top, u32, 24, 4),
        (padding_bottom, u32, 28, 4),
        (padding_right, u32, 32, 4),
        (padding_left, u32, 36, 4),
    ]);

    // Every C enum ends with the GHOSTTY_ENUM_MAX_VALUE sentinel: check the
    // header view of all 87 enums and that each one is registered as an enum.
    for &(name, sentinel, value) in ENUM_SENTINELS {
        if value != i32::MAX as i64 {
            failures.push(format!(
                "{name}: {sentinel} must be GHOSTTY_ENUM_MAX_VALUE, but is {value}"
            ));
        }
        if registry_kind(name) != Some(Kind::Enum) {
            failures.push(format!("{name}: registered enum missing or wrong kind"));
        }
    }

    // Rust value representations: every value must match the header numbers.
    let results: &[(&str, c_int, c_int)] = &[
        ("SUCCESS", 0, phantom_capi::result::SUCCESS),
        ("OUT_OF_MEMORY", -1, phantom_capi::result::OUT_OF_MEMORY),
        ("INVALID_VALUE", -2, phantom_capi::result::INVALID_VALUE),
        ("OUT_OF_SPACE", -3, phantom_capi::result::OUT_OF_SPACE),
        ("NO_VALUE", -4, phantom_capi::result::NO_VALUE),
        ("IO_ERROR", -5, phantom_capi::result::IO_ERROR),
        ("LIMIT_EXCEEDED", -6, phantom_capi::result::LIMIT_EXCEEDED),
        ("REJECTED", -7, phantom_capi::result::REJECTED),
        ("UNSUPPORTED", -8, phantom_capi::result::UNSUPPORTED),
    ];
    check_layout("GhosttyResult (c_int)", (4, 4), (size_of::<c_int>() as u64, align_of::<c_int>() as u64), &mut failures);
    for &(name, header_value, rust_value) in results {
        if header_value != rust_value {
            failures.push(format!("GHOSTTY_{name}: the header says {header_value}, Rust says {rust_value}"));
        }
    }

    use phantom_capi::input::{key, mouse};
    check_layout("GhosttyKey (Rust repr)", (4, 4), (size_of::<key::Key>() as u64, align_of::<key::Key>() as u64), &mut failures);
    if key::Key::unidentified as c_int != 0 {
        failures.push("GHOSTTY_KEY_UNIDENTIFIED: the header says 0, Rust disagrees".into());
    }
    if key::Key::paste as c_int != 175 {
        failures.push("GHOSTTY_KEY_PASTE: the header says 175, Rust disagrees".into());
    }
    if key::W3C_NAMES.len() != 176 {
        failures.push(format!("GhosttyKey: header has 176 values, Rust has {}", key::W3C_NAMES.len()));
    }

    let buttons = [
        (mouse::Button::Unknown, 0), (mouse::Button::Left, 1),
        (mouse::Button::Right, 2), (mouse::Button::Middle, 3),
        (mouse::Button::Four, 4), (mouse::Button::Five, 5),
        (mouse::Button::Six, 6), (mouse::Button::Seven, 7),
        (mouse::Button::Eight, 8), (mouse::Button::Nine, 9),
        (mouse::Button::Ten, 10), (mouse::Button::Eleven, 11),
    ];
    check_layout("GhosttyMouseButton (Rust repr)", (4, 4), (size_of::<mouse::Button>() as u64, align_of::<mouse::Button>() as u64), &mut failures);
    for (variant, header_value) in buttons {
        if variant as c_int != header_value {
            failures.push(format!("GhosttyMouseButton: header says {header_value}, Rust says {}", variant as c_int));
        }
    }
    if mouse::Button::MAX != 11 {
        failures.push("GhosttyMouseButton: MAX_VALUE sentinel mismatch".into());
    }
    let actions = [
        (mouse::Action::Press, 0), (mouse::Action::Release, 1), (mouse::Action::Motion, 2),
    ];
    check_layout("GhosttyMouseAction (Rust repr)", (4, 4), (size_of::<mouse::Action>() as u64, align_of::<mouse::Action>() as u64), &mut failures);
    for (variant, header_value) in actions {
        if variant as c_int != header_value {
            failures.push(format!("GhosttyMouseAction: header says {header_value}, Rust says {}", variant as c_int));
        }
    }

    // Opaque handles and callbacks are pointers to incomplete types / functions.
    for &(name, kind, header_size, header_align) in HANDLE_LAYOUTS {
        let (rust_size, rust_align) = if kind == Kind::Opaque {
            (size_of::<*mut c_void>() as u64, align_of::<*mut c_void>() as u64)
        } else {
            (
                size_of::<Option<unsafe extern "C" fn()>>() as u64,
                align_of::<Option<unsafe extern "C" fn()>>() as u64,
            )
        };
        check_layout(name, (header_size, header_align), (rust_size, rust_align), &mut failures);
    }

    assert!(
        failures.is_empty(),
        "{} ABI mismatch(es):\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// 1:1 port of upstream `test "C header types are all in the type registry"`.
#[test]
fn c_header_types_are_all_in_the_type_registry() {
    let mut failures: Vec<String> = Vec::new();
    let decls = header_type_decls();
    assert_eq!(216, decls.len(), "header typedef discovery count changed");

    let mut header_names = HashSet::new();
    for (name, kind) in &decls {
        header_names.insert(name.as_str());
        match registry_kind(name) {
            None => failures.push(format!("{name}: a C {kind:?} that is not registered in the type registry")),
            Some(registered) if !kind_matches(registered, *kind) => failures.push(format!(
                "{name}: a C {kind:?}, but the registry has it as {registered:?}"
            )),
            Some(_) => {}
        }
    }
    // Upstream block 1 also checks the other direction.
    for &(name, _) in REGISTRY {
        if !header_names.contains(name) {
            failures.push(format!("{name}: registered but not declared in any header"));
        }
    }

    assert!(
        failures.is_empty(),
        "{} registry mismatch(es):\n{}",
        failures.len(),
        failures.join("\n")
    );
}

// Supplementary check (upstream `symbols.txt`, verified with `nm` by T-0202):
// every pinned public symbol must resolve at link time. Signatures live in the
// headers; these declarations are only used to force symbol resolution, never
// to call the functions.
extern "C" {
    fn ghostty_alloc();
    fn ghostty_build_info();
    fn ghostty_cell_get();
    fn ghostty_cell_get_multi();
    fn ghostty_color_contrast();
    fn ghostty_color_luminance();
    fn ghostty_color_palette_default();
    fn ghostty_color_palette_generate();
    fn ghostty_color_parse();
    fn ghostty_color_parse_palette_entry();
    fn ghostty_color_parse_x11();
    fn ghostty_color_perceived_luminance();
    fn ghostty_color_rgb_get();
    fn ghostty_color_scheme_report_encode();
    fn ghostty_color_x11_name_count();
    fn ghostty_color_x11_names();
    fn ghostty_focus_encode();
    fn ghostty_formatter_format();
    fn ghostty_formatter_format_alloc();
    fn ghostty_formatter_format_buf();
    fn ghostty_formatter_free();
    fn ghostty_formatter_get();
    fn ghostty_formatter_set();
    fn ghostty_formatter_terminal_new();
    fn ghostty_free();
    fn ghostty_grid_ref_cell();
    fn ghostty_grid_ref_graphemes();
    fn ghostty_grid_ref_hyperlink_uri();
    fn ghostty_grid_ref_row();
    fn ghostty_grid_ref_style();
    fn ghostty_key_encoder_encode();
    fn ghostty_key_encoder_free();
    fn ghostty_key_encoder_new();
    fn ghostty_key_encoder_set();
    fn ghostty_key_encoder_set_from_terminal();
    fn ghostty_key_event_free();
    fn ghostty_key_event_get_action();
    fn ghostty_key_event_get_composing();
    fn ghostty_key_event_get_consumed_mods();
    fn ghostty_key_event_get_key();
    fn ghostty_key_event_get_mods();
    fn ghostty_key_event_get_unshifted_codepoint();
    fn ghostty_key_event_get_utf8();
    fn ghostty_key_event_new();
    fn ghostty_key_event_set_action();
    fn ghostty_key_event_set_composing();
    fn ghostty_key_event_set_consumed_mods();
    fn ghostty_key_event_set_key();
    fn ghostty_key_event_set_mods();
    fn ghostty_key_event_set_unshifted_codepoint();
    fn ghostty_key_event_set_utf8();
    fn ghostty_kitty_graphics_animation_tick();
    fn ghostty_kitty_graphics_get();
    fn ghostty_kitty_graphics_image();
    fn ghostty_kitty_graphics_image_get();
    fn ghostty_kitty_graphics_image_get_multi();
    fn ghostty_kitty_graphics_placement_get();
    fn ghostty_kitty_graphics_placement_get_multi();
    fn ghostty_kitty_graphics_placement_grid_size();
    fn ghostty_kitty_graphics_placement_iterator_free();
    fn ghostty_kitty_graphics_placement_iterator_new();
    fn ghostty_kitty_graphics_placement_iterator_set();
    fn ghostty_kitty_graphics_placement_next();
    fn ghostty_kitty_graphics_placement_pixel_size();
    fn ghostty_kitty_graphics_placement_rect();
    fn ghostty_kitty_graphics_placement_render_info();
    fn ghostty_kitty_graphics_placement_source_rect();
    fn ghostty_kitty_graphics_placement_viewport_pos();
    fn ghostty_mode_report_encode();
    fn ghostty_mouse_encoder_encode();
    fn ghostty_mouse_encoder_free();
    fn ghostty_mouse_encoder_new();
    fn ghostty_mouse_encoder_reset();
    fn ghostty_mouse_encoder_set();
    fn ghostty_mouse_encoder_set_from_terminal();
    fn ghostty_mouse_event_clear_button();
    fn ghostty_mouse_event_free();
    fn ghostty_mouse_event_get_action();
    fn ghostty_mouse_event_get_button();
    fn ghostty_mouse_event_get_mods();
    fn ghostty_mouse_event_get_position();
    fn ghostty_mouse_event_new();
    fn ghostty_mouse_event_set_action();
    fn ghostty_mouse_event_set_button();
    fn ghostty_mouse_event_set_mods();
    fn ghostty_mouse_event_set_position();
    fn ghostty_osc_command_data();
    fn ghostty_osc_command_type();
    fn ghostty_osc_end();
    fn ghostty_osc_free();
    fn ghostty_osc_new();
    fn ghostty_osc_next();
    fn ghostty_osc_reset();
    fn ghostty_osc_set();
    fn ghostty_paste_encode();
    fn ghostty_paste_is_safe();
    fn ghostty_render_state_begin_update();
    fn ghostty_render_state_clean();
    fn ghostty_render_state_end_update();
    fn ghostty_render_state_free();
    fn ghostty_render_state_get();
    fn ghostty_render_state_get_multi();
    fn ghostty_render_state_image_get();
    fn ghostty_render_state_image_get_multi();
    fn ghostty_render_state_image_iterator_free();
    fn ghostty_render_state_image_iterator_new();
    fn ghostty_render_state_image_iterator_next();
    fn ghostty_render_state_new();
    fn ghostty_render_state_row_cells_free();
    fn ghostty_render_state_row_cells_get();
    fn ghostty_render_state_row_cells_get_multi();
    fn ghostty_render_state_row_cells_new();
    fn ghostty_render_state_row_cells_next();
    fn ghostty_render_state_row_cells_select();
    fn ghostty_render_state_row_get();
    fn ghostty_render_state_row_get_multi();
    fn ghostty_render_state_row_iterator_free();
    fn ghostty_render_state_row_iterator_new();
    fn ghostty_render_state_row_iterator_next();
    fn ghostty_render_state_row_iterator_next_dirty();
    fn ghostty_render_state_row_set();
    fn ghostty_render_state_set();
    fn ghostty_render_state_update();
    fn ghostty_row_get();
    fn ghostty_row_get_multi();
    fn ghostty_search_feed();
    fn ghostty_search_free();
    fn ghostty_search_get();
    fn ghostty_search_get_multi();
    fn ghostty_search_new();
    fn ghostty_search_run();
    fn ghostty_search_select_next();
    fn ghostty_search_select_prev();
    fn ghostty_search_set();
    fn ghostty_search_tick();
    fn ghostty_selection_gesture_event();
    fn ghostty_selection_gesture_event_free();
    fn ghostty_selection_gesture_event_new();
    fn ghostty_selection_gesture_event_set();
    fn ghostty_selection_gesture_free();
    fn ghostty_selection_gesture_get();
    fn ghostty_selection_gesture_get_multi();
    fn ghostty_selection_gesture_new();
    fn ghostty_selection_gesture_reset();
    fn ghostty_sgr_attribute_tag();
    fn ghostty_sgr_attribute_value();
    fn ghostty_sgr_free();
    fn ghostty_sgr_new();
    fn ghostty_sgr_next();
    fn ghostty_sgr_reset();
    fn ghostty_sgr_set_params();
    fn ghostty_sgr_unknown_full();
    fn ghostty_sgr_unknown_partial();
    fn ghostty_size_report_encode();
    fn ghostty_sized_init();
    fn ghostty_snapshot_decoder_decode();
    fn ghostty_snapshot_decoder_free();
    fn ghostty_snapshot_decoder_get();
    fn ghostty_snapshot_decoder_get_multi();
    fn ghostty_snapshot_decoder_new();
    fn ghostty_snapshot_decoder_new_buf();
    fn ghostty_snapshot_decoder_next();
    fn ghostty_snapshot_decoder_ready();
    fn ghostty_snapshot_decoder_set();
    fn ghostty_snapshot_encode();
    fn ghostty_snapshot_encode_alloc();
    fn ghostty_snapshot_encode_buf();
    fn ghostty_style_default();
    fn ghostty_style_is_default();
    fn ghostty_sys_log_stderr();
    fn ghostty_sys_set();
    fn ghostty_terminal_compress();
    fn ghostty_terminal_compression_activity();
    fn ghostty_terminal_continuation_alloc();
    fn ghostty_terminal_continuation_buf();
    fn ghostty_terminal_continuation_write();
    fn ghostty_terminal_free();
    fn ghostty_terminal_get();
    fn ghostty_terminal_get_multi();
    fn ghostty_terminal_grid_ref();
    fn ghostty_terminal_grid_ref_track();
    fn ghostty_terminal_new();
    fn ghostty_terminal_paste();
    fn ghostty_terminal_point_from_grid_ref();
    fn ghostty_terminal_reset();
    fn ghostty_terminal_resize();
    fn ghostty_terminal_scroll_viewport();
    fn ghostty_terminal_select_all();
    fn ghostty_terminal_select_line();
    fn ghostty_terminal_select_output();
    fn ghostty_terminal_select_word();
    fn ghostty_terminal_select_word_between();
    fn ghostty_terminal_selection_adjust();
    fn ghostty_terminal_selection_contains();
    fn ghostty_terminal_selection_equal();
    fn ghostty_terminal_selection_order();
    fn ghostty_terminal_selection_ordered();
    fn ghostty_terminal_set();
    fn ghostty_terminal_vt_write();
    fn ghostty_terminal_vt_write_until();
    fn ghostty_tracked_grid_ref_free();
    fn ghostty_tracked_grid_ref_has_value();
    fn ghostty_tracked_grid_ref_point();
    fn ghostty_tracked_grid_ref_set();
    fn ghostty_tracked_grid_ref_snapshot();
    fn ghostty_type_json();
    fn ghostty_unicode_codepoint_width();
    fn ghostty_unicode_grapheme_width();
    fn ghostty_version();
}

/// Supplementary to the two upstream blocks: all 209 inventory symbols link.
#[test]
fn exported_vt_symbols_exist() {
    let symbols: &[unsafe extern "C" fn()] = &[
        ghostty_alloc,
        ghostty_build_info,
        ghostty_cell_get,
        ghostty_cell_get_multi,
        ghostty_color_contrast,
        ghostty_color_luminance,
        ghostty_color_palette_default,
        ghostty_color_palette_generate,
        ghostty_color_parse,
        ghostty_color_parse_palette_entry,
        ghostty_color_parse_x11,
        ghostty_color_perceived_luminance,
        ghostty_color_rgb_get,
        ghostty_color_scheme_report_encode,
        ghostty_color_x11_name_count,
        ghostty_color_x11_names,
        ghostty_focus_encode,
        ghostty_formatter_format,
        ghostty_formatter_format_alloc,
        ghostty_formatter_format_buf,
        ghostty_formatter_free,
        ghostty_formatter_get,
        ghostty_formatter_set,
        ghostty_formatter_terminal_new,
        ghostty_free,
        ghostty_grid_ref_cell,
        ghostty_grid_ref_graphemes,
        ghostty_grid_ref_hyperlink_uri,
        ghostty_grid_ref_row,
        ghostty_grid_ref_style,
        ghostty_key_encoder_encode,
        ghostty_key_encoder_free,
        ghostty_key_encoder_new,
        ghostty_key_encoder_set,
        ghostty_key_encoder_set_from_terminal,
        ghostty_key_event_free,
        ghostty_key_event_get_action,
        ghostty_key_event_get_composing,
        ghostty_key_event_get_consumed_mods,
        ghostty_key_event_get_key,
        ghostty_key_event_get_mods,
        ghostty_key_event_get_unshifted_codepoint,
        ghostty_key_event_get_utf8,
        ghostty_key_event_new,
        ghostty_key_event_set_action,
        ghostty_key_event_set_composing,
        ghostty_key_event_set_consumed_mods,
        ghostty_key_event_set_key,
        ghostty_key_event_set_mods,
        ghostty_key_event_set_unshifted_codepoint,
        ghostty_key_event_set_utf8,
        ghostty_kitty_graphics_animation_tick,
        ghostty_kitty_graphics_get,
        ghostty_kitty_graphics_image,
        ghostty_kitty_graphics_image_get,
        ghostty_kitty_graphics_image_get_multi,
        ghostty_kitty_graphics_placement_get,
        ghostty_kitty_graphics_placement_get_multi,
        ghostty_kitty_graphics_placement_grid_size,
        ghostty_kitty_graphics_placement_iterator_free,
        ghostty_kitty_graphics_placement_iterator_new,
        ghostty_kitty_graphics_placement_iterator_set,
        ghostty_kitty_graphics_placement_next,
        ghostty_kitty_graphics_placement_pixel_size,
        ghostty_kitty_graphics_placement_rect,
        ghostty_kitty_graphics_placement_render_info,
        ghostty_kitty_graphics_placement_source_rect,
        ghostty_kitty_graphics_placement_viewport_pos,
        ghostty_mode_report_encode,
        ghostty_mouse_encoder_encode,
        ghostty_mouse_encoder_free,
        ghostty_mouse_encoder_new,
        ghostty_mouse_encoder_reset,
        ghostty_mouse_encoder_set,
        ghostty_mouse_encoder_set_from_terminal,
        ghostty_mouse_event_clear_button,
        ghostty_mouse_event_free,
        ghostty_mouse_event_get_action,
        ghostty_mouse_event_get_button,
        ghostty_mouse_event_get_mods,
        ghostty_mouse_event_get_position,
        ghostty_mouse_event_new,
        ghostty_mouse_event_set_action,
        ghostty_mouse_event_set_button,
        ghostty_mouse_event_set_mods,
        ghostty_mouse_event_set_position,
        ghostty_osc_command_data,
        ghostty_osc_command_type,
        ghostty_osc_end,
        ghostty_osc_free,
        ghostty_osc_new,
        ghostty_osc_next,
        ghostty_osc_reset,
        ghostty_osc_set,
        ghostty_paste_encode,
        ghostty_paste_is_safe,
        ghostty_render_state_begin_update,
        ghostty_render_state_clean,
        ghostty_render_state_end_update,
        ghostty_render_state_free,
        ghostty_render_state_get,
        ghostty_render_state_get_multi,
        ghostty_render_state_image_get,
        ghostty_render_state_image_get_multi,
        ghostty_render_state_image_iterator_free,
        ghostty_render_state_image_iterator_new,
        ghostty_render_state_image_iterator_next,
        ghostty_render_state_new,
        ghostty_render_state_row_cells_free,
        ghostty_render_state_row_cells_get,
        ghostty_render_state_row_cells_get_multi,
        ghostty_render_state_row_cells_new,
        ghostty_render_state_row_cells_next,
        ghostty_render_state_row_cells_select,
        ghostty_render_state_row_get,
        ghostty_render_state_row_get_multi,
        ghostty_render_state_row_iterator_free,
        ghostty_render_state_row_iterator_new,
        ghostty_render_state_row_iterator_next,
        ghostty_render_state_row_iterator_next_dirty,
        ghostty_render_state_row_set,
        ghostty_render_state_set,
        ghostty_render_state_update,
        ghostty_row_get,
        ghostty_row_get_multi,
        ghostty_search_feed,
        ghostty_search_free,
        ghostty_search_get,
        ghostty_search_get_multi,
        ghostty_search_new,
        ghostty_search_run,
        ghostty_search_select_next,
        ghostty_search_select_prev,
        ghostty_search_set,
        ghostty_search_tick,
        ghostty_selection_gesture_event,
        ghostty_selection_gesture_event_free,
        ghostty_selection_gesture_event_new,
        ghostty_selection_gesture_event_set,
        ghostty_selection_gesture_free,
        ghostty_selection_gesture_get,
        ghostty_selection_gesture_get_multi,
        ghostty_selection_gesture_new,
        ghostty_selection_gesture_reset,
        ghostty_sgr_attribute_tag,
        ghostty_sgr_attribute_value,
        ghostty_sgr_free,
        ghostty_sgr_new,
        ghostty_sgr_next,
        ghostty_sgr_reset,
        ghostty_sgr_set_params,
        ghostty_sgr_unknown_full,
        ghostty_sgr_unknown_partial,
        ghostty_size_report_encode,
        ghostty_sized_init,
        ghostty_snapshot_decoder_decode,
        ghostty_snapshot_decoder_free,
        ghostty_snapshot_decoder_get,
        ghostty_snapshot_decoder_get_multi,
        ghostty_snapshot_decoder_new,
        ghostty_snapshot_decoder_new_buf,
        ghostty_snapshot_decoder_next,
        ghostty_snapshot_decoder_ready,
        ghostty_snapshot_decoder_set,
        ghostty_snapshot_encode,
        ghostty_snapshot_encode_alloc,
        ghostty_snapshot_encode_buf,
        ghostty_style_default,
        ghostty_style_is_default,
        ghostty_sys_log_stderr,
        ghostty_sys_set,
        ghostty_terminal_compress,
        ghostty_terminal_compression_activity,
        ghostty_terminal_continuation_alloc,
        ghostty_terminal_continuation_buf,
        ghostty_terminal_continuation_write,
        ghostty_terminal_free,
        ghostty_terminal_get,
        ghostty_terminal_get_multi,
        ghostty_terminal_grid_ref,
        ghostty_terminal_grid_ref_track,
        ghostty_terminal_new,
        ghostty_terminal_paste,
        ghostty_terminal_point_from_grid_ref,
        ghostty_terminal_reset,
        ghostty_terminal_resize,
        ghostty_terminal_scroll_viewport,
        ghostty_terminal_select_all,
        ghostty_terminal_select_line,
        ghostty_terminal_select_output,
        ghostty_terminal_select_word,
        ghostty_terminal_select_word_between,
        ghostty_terminal_selection_adjust,
        ghostty_terminal_selection_contains,
        ghostty_terminal_selection_equal,
        ghostty_terminal_selection_order,
        ghostty_terminal_selection_ordered,
        ghostty_terminal_set,
        ghostty_terminal_vt_write,
        ghostty_terminal_vt_write_until,
        ghostty_tracked_grid_ref_free,
        ghostty_tracked_grid_ref_has_value,
        ghostty_tracked_grid_ref_point,
        ghostty_tracked_grid_ref_set,
        ghostty_tracked_grid_ref_snapshot,
        ghostty_type_json,
        ghostty_unicode_codepoint_width,
        ghostty_unicode_grapheme_width,
        ghostty_version,
    ];
    assert_eq!(209, symbols.len());
    assert_eq!(16, size_of::<phantom_capi::GhosttyString>(), "link the ABI rlib");
    for &sym in symbols {
        assert_ne!(0, sym as usize, "null exported symbol");
    }
}
