<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT) -->
<!-- Analysis/report document, not ported source. Upstream pin: c4b980bff796ec248a395241593779c5bfa08a29 -->

# Internal embedder ABI symbol inventory (T-0203)

Source of truth: upstream `include/ghostty.h` (1317 lines), pinned at
`c4b980bff796ec248a395241593779c5bfa08a29`. Exactly **92** `GHOSTTY_API`
function declarations were extracted by joining each multi-line declaration
(`GHOSTTY_API ...;`). All 92 have a `#[no_mangle] pub extern "C"` export in
`port/phantom-capi/src/internal/`, grouped into `general`, `config`, `app`,
`surface`, `inspector` and `action` modules.

**Implemented: 57. Deferred: 35. Total: 92.**

"Deferred" describes semantics, not the symbol: every deferred function is
still exported so `nm -D` matches `ghostty.h`. A deferred body is either a
neutral value (documented per row) or `todo!("DEFERRED: ...")` for the six
macOS/Metal-only entries. No C-facing layout was invented: the value types in
`internal/types.rs` were checked against `gcc -I upstream/include` (sizes and
offsets in `notes/coverage/T-0203.md`).

There are **no** `ghostty_action_*` function declarations in the pinned header.
The `action_` family is the opaque `Action` handle plus `ghostty_action_s`
passed to `ghostty_runtime_config_s.action_cb` (ghostty.h:1115-1117), produced
by `ghostty_surface_binding_action`.

| # | Symbol | Header line | Exact declaration | Status | Reason |
|---:|---|---:|---|---|---|
| 1 | `ghostty_init` | 1165 | `GHOSTTY_API int ghostty_init(uintptr_t, char* GHOSTTY_NULLABLE* GHOSTTY_NONNULL);` | implemented |  |
| 2 | `ghostty_cli_try_action` | 1166 | `GHOSTTY_API void ghostty_cli_try_action(void);` | implemented |  |
| 3 | `ghostty_info` | 1167 | `GHOSTTY_API ghostty_info_s ghostty_info(void);` | implemented |  |
| 4 | `ghostty_translate` | 1168 | `GHOSTTY_API const char* ghostty_translate(const char*);` | implemented |  |
| 5 | `ghostty_string_free` | 1169 | `GHOSTTY_API void ghostty_string_free(ghostty_string_s);` | implemented |  |
| 6 | `ghostty_config_new` | 1171 | `GHOSTTY_API ghostty_config_t GHOSTTY_NULLABLE ghostty_config_new();` | implemented |  |
| 7 | `ghostty_config_free` | 1172 | `GHOSTTY_API void ghostty_config_free(ghostty_config_t GHOSTTY_NULLABLE);` | implemented |  |
| 8 | `ghostty_config_clone` | 1173 | `GHOSTTY_API ghostty_config_t GHOSTTY_NULLABLE ghostty_config_clone(ghostty_config_t);` | implemented |  |
| 9 | `ghostty_config_load_cli_args` | 1174 | `GHOSTTY_API void ghostty_config_load_cli_args(ghostty_config_t);` | implemented |  |
| 10 | `ghostty_config_load_file` | 1175 | `GHOSTTY_API void ghostty_config_load_file(ghostty_config_t, const char*);` | implemented |  |
| 11 | `ghostty_config_load_default_files` | 1176 | `GHOSTTY_API void ghostty_config_load_default_files(ghostty_config_t);` | implemented |  |
| 12 | `ghostty_config_load_recursive_files` | 1177 | `GHOSTTY_API void ghostty_config_load_recursive_files(ghostty_config_t);` | implemented |  |
| 13 | `ghostty_config_finalize` | 1178 | `GHOSTTY_API void ghostty_config_finalize(ghostty_config_t);` | implemented |  |
| 14 | `ghostty_config_get` | 1179 | `GHOSTTY_API bool ghostty_config_get(ghostty_config_t, void*, const char*, uintptr_t);` | implemented |  |
| 15 | `ghostty_config_trigger` | 1180 | `GHOSTTY_API ghostty_input_trigger_s ghostty_config_trigger(ghostty_config_t, const char*, uintptr_t);` | implemented |  |
| 16 | `ghostty_config_key_is_binding` | 1183 | `GHOSTTY_API bool ghostty_config_key_is_binding(ghostty_config_t, ghostty_input_key_s);` | implemented |  |
| 17 | `ghostty_config_diagnostics_count` | 1184 | `GHOSTTY_API uint32_t ghostty_config_diagnostics_count(ghostty_config_t);` | implemented |  |
| 18 | `ghostty_config_get_diagnostic` | 1185 | `GHOSTTY_API ghostty_diagnostic_s ghostty_config_get_diagnostic(ghostty_config_t, uint32_t);` | implemented |  |
| 19 | `ghostty_config_open_path` | 1186 | `GHOSTTY_API ghostty_string_s ghostty_config_open_path(void);` | deferred | OS-editor launch is apprt-owned; returns upstream's empty string |
| 20 | `ghostty_app_new` | 1188 | `GHOSTTY_API ghostty_app_t GHOSTTY_NULLABLE ghostty_app_new(const ghostty_runtime_config_s*, ghostty_config_t);` | implemented |  |
| 21 | `ghostty_app_free` | 1190 | `GHOSTTY_API void ghostty_app_free(ghostty_app_t);` | implemented |  |
| 22 | `ghostty_app_tick` | 1191 | `GHOSTTY_API void ghostty_app_tick(ghostty_app_t);` | implemented |  |
| 23 | `ghostty_app_userdata` | 1192 | `GHOSTTY_API void* GHOSTTY_NULLABLE ghostty_app_userdata(ghostty_app_t);` | implemented |  |
| 24 | `ghostty_app_set_focus` | 1193 | `GHOSTTY_API void ghostty_app_set_focus(ghostty_app_t, bool);` | implemented |  |
| 25 | `ghostty_app_key` | 1194 | `GHOSTTY_API bool ghostty_app_key(ghostty_app_t, ghostty_input_key_s);` | implemented |  |
| 26 | `ghostty_app_keyboard_changed` | 1195 | `GHOSTTY_API void ghostty_app_keyboard_changed(ghostty_app_t);` | deferred | keymap reload is apprt-owned (`App.reloadKeymap`) |
| 27 | `ghostty_app_open_config` | 1196 | `GHOSTTY_API void ghostty_app_open_config(ghostty_app_t);` | implemented |  |
| 28 | `ghostty_app_update_config` | 1197 | `GHOSTTY_API void ghostty_app_update_config(ghostty_app_t, ghostty_config_t);` | implemented |  |
| 29 | `ghostty_app_needs_confirm_quit` | 1198 | `GHOSTTY_API bool ghostty_app_needs_confirm_quit(ghostty_app_t);` | implemented |  |
| 30 | `ghostty_app_has_global_keybinds` | 1199 | `GHOSTTY_API bool ghostty_app_has_global_keybinds(ghostty_app_t);` | implemented |  |
| 31 | `ghostty_app_set_color_scheme` | 1200 | `GHOSTTY_API void ghostty_app_set_color_scheme(ghostty_app_t, ghostty_color_scheme_e);` | implemented |  |
| 32 | `ghostty_surface_config_new` | 1202 | `GHOSTTY_API ghostty_surface_config_s ghostty_surface_config_new();` | implemented |  |
| 33 | `ghostty_surface_new` | 1204 | `GHOSTTY_API ghostty_surface_t GHOSTTY_NULLABLE ghostty_surface_new(ghostty_app_t, const ghostty_surface_config_s*);` | implemented |  |
| 34 | `ghostty_surface_free` | 1206 | `GHOSTTY_API void ghostty_surface_free(ghostty_surface_t);` | implemented |  |
| 35 | `ghostty_surface_userdata` | 1207 | `GHOSTTY_API void* GHOSTTY_NULLABLE ghostty_surface_userdata(ghostty_surface_t);` | implemented |  |
| 36 | `ghostty_surface_app` | 1208 | `GHOSTTY_API ghostty_app_t ghostty_surface_app(ghostty_surface_t);` | implemented |  |
| 37 | `ghostty_surface_inherited_config` | 1209 | `GHOSTTY_API ghostty_surface_config_s ghostty_surface_inherited_config(ghostty_surface_t, ghostty_surface_context_e);` | implemented |  |
| 38 | `ghostty_surface_update_config` | 1210 | `GHOSTTY_API void ghostty_surface_update_config(ghostty_surface_t, ghostty_config_t);` | implemented |  |
| 39 | `ghostty_surface_needs_confirm_quit` | 1211 | `GHOSTTY_API bool ghostty_surface_needs_confirm_quit(ghostty_surface_t);` | implemented |  |
| 40 | `ghostty_surface_process_exited` | 1212 | `GHOSTTY_API bool ghostty_surface_process_exited(ghostty_surface_t);` | implemented |  |
| 41 | `ghostty_surface_refresh` | 1213 | `GHOSTTY_API void ghostty_surface_refresh(ghostty_surface_t);` | implemented |  |
| 42 | `ghostty_surface_draw` | 1214 | `GHOSTTY_API void ghostty_surface_draw(ghostty_surface_t);` | implemented |  |
| 43 | `ghostty_surface_set_content_scale` | 1215 | `GHOSTTY_API void ghostty_surface_set_content_scale(ghostty_surface_t, double, double);` | implemented |  |
| 44 | `ghostty_surface_set_focus` | 1216 | `GHOSTTY_API void ghostty_surface_set_focus(ghostty_surface_t, bool);` | implemented |  |
| 45 | `ghostty_surface_set_occlusion` | 1217 | `GHOSTTY_API void ghostty_surface_set_occlusion(ghostty_surface_t, bool);` | implemented |  |
| 46 | `ghostty_surface_set_size` | 1218 | `GHOSTTY_API void ghostty_surface_set_size(ghostty_surface_t, uint32_t, uint32_t);` | implemented |  |
| 47 | `ghostty_surface_size` | 1219 | `GHOSTTY_API ghostty_surface_size_s ghostty_surface_size(ghostty_surface_t);` | implemented |  |
| 48 | `ghostty_surface_foreground_pid` | 1220 | `GHOSTTY_API uint64_t ghostty_surface_foreground_pid(ghostty_surface_t);` | deferred | PTY pid is not exposed through the T-0120 `IoSeam` |
| 49 | `ghostty_surface_tty_name` | 1221 | `GHOSTTY_API ghostty_string_s ghostty_surface_tty_name(ghostty_surface_t);` | deferred | termio tty name is not exposed through the seam; returns empty string |
| 50 | `ghostty_surface_set_color_scheme` | 1222 | `GHOSTTY_API void ghostty_surface_set_color_scheme(ghostty_surface_t, ghostty_color_scheme_e);` | implemented |  |
| 51 | `ghostty_surface_key_translation_mods` | 1224 | `GHOSTTY_API ghostty_input_mods_e ghostty_surface_key_translation_mods(ghostty_surface_t, ghostty_input_mods_e);` | implemented |  |
| 52 | `ghostty_surface_key` | 1226 | `GHOSTTY_API bool ghostty_surface_key(ghostty_surface_t, ghostty_input_key_s);` | implemented |  |
| 53 | `ghostty_surface_key_is_binding` | 1227 | `GHOSTTY_API bool ghostty_surface_key_is_binding(ghostty_surface_t, ghostty_input_key_s, ghostty_binding_flags_e* GHOSTTY_NULLABLE);` | implemented |  |
| 54 | `ghostty_surface_text` | 1230 | `GHOSTTY_API void ghostty_surface_text(ghostty_surface_t, const char*, uintptr_t);` | implemented |  |
| 55 | `ghostty_surface_paste_text` | 1231 | `GHOSTTY_API void ghostty_surface_paste_text(ghostty_surface_t, const char*, uintptr_t);` | implemented |  |
| 56 | `ghostty_surface_preedit` | 1232 | `GHOSTTY_API void ghostty_surface_preedit(ghostty_surface_t, const char* GHOSTTY_NULLABLE, uintptr_t);` | deferred | IME preedit state is apprt-owned |
| 57 | `ghostty_surface_mouse_captured` | 1233 | `GHOSTTY_API bool ghostty_surface_mouse_captured(ghostty_surface_t);` | deferred | pointer capture is apprt-owned; always false on this build |
| 58 | `ghostty_surface_mouse_button` | 1234 | `GHOSTTY_API bool ghostty_surface_mouse_button(ghostty_surface_t, ghostty_input_mouse_state_e, ghostty_input_mouse_button_e, ghostty_input_mods_e);` | deferred | core surface has no mouse callback; only mods are recorded |
| 59 | `ghostty_surface_mouse_pos` | 1238 | `GHOSTTY_API void ghostty_surface_mouse_pos(ghostty_surface_t, double, double, ghostty_input_mods_e);` | deferred | hit-testing needs unported screen state (T-0101) |
| 60 | `ghostty_surface_mouse_scroll` | 1242 | `GHOSTTY_API void ghostty_surface_mouse_scroll(ghostty_surface_t, double, double, ghostty_input_scroll_mods_t);` | deferred | scroll encoding needs terminal mode state (T-0101) |
| 61 | `ghostty_surface_mouse_pressure` | 1246 | `GHOSTTY_API void ghostty_surface_mouse_pressure(ghostty_surface_t, uint32_t, double);` | deferred | pressure-stage state is apprt-owned |
| 62 | `ghostty_surface_ime_point` | 1247 | `GHOSTTY_API void ghostty_surface_ime_point(ghostty_surface_t, double*, double*, double*, double*);` | deferred | IME placement is apprt-owned |
| 63 | `ghostty_surface_request_close` | 1248 | `GHOSTTY_API void ghostty_surface_request_close(ghostty_surface_t);` | implemented |  |
| 64 | `ghostty_surface_split` | 1249 | `GHOSTTY_API void ghostty_surface_split(ghostty_surface_t, ghostty_action_split_direction_e);` | deferred | split tree is apprt-owned |
| 65 | `ghostty_surface_split_focus` | 1250 | `GHOSTTY_API void ghostty_surface_split_focus(ghostty_surface_t, ghostty_action_goto_split_e);` | deferred | split tree is apprt-owned |
| 66 | `ghostty_surface_split_resize` | 1252 | `GHOSTTY_API void ghostty_surface_split_resize(ghostty_surface_t, ghostty_action_resize_split_direction_e, uint16_t);` | deferred | split tree is apprt-owned |
| 67 | `ghostty_surface_split_equalize` | 1255 | `GHOSTTY_API void ghostty_surface_split_equalize(ghostty_surface_t);` | deferred | split tree is apprt-owned |
| 68 | `ghostty_surface_binding_action` | 1256 | `GHOSTTY_API bool ghostty_surface_binding_action(ghostty_surface_t, const char*, uintptr_t);` | implemented |  |
| 69 | `ghostty_surface_complete_clipboard_request` | 1257 | `GHOSTTY_API void ghostty_surface_complete_clipboard_request(ghostty_surface_t, const ghostty_clipboard_complete_s*, void*);` | deferred | clipboard reply channel is apprt-owned |
| 70 | `ghostty_surface_deny_clipboard_request` | 1261 | `GHOSTTY_API void ghostty_surface_deny_clipboard_request(ghostty_surface_t, void*);` | deferred | clipboard reply channel is apprt-owned |
| 71 | `ghostty_surface_has_selection` | 1263 | `GHOSTTY_API bool ghostty_surface_has_selection(ghostty_surface_t);` | implemented |  |
| 72 | `ghostty_surface_read_selection` | 1264 | `GHOSTTY_API bool ghostty_surface_read_selection(ghostty_surface_t, ghostty_text_s*);` | implemented |  |
| 73 | `ghostty_surface_read_text` | 1265 | `GHOSTTY_API bool ghostty_surface_read_text(ghostty_surface_t, ghostty_selection_s, ghostty_text_s*);` | deferred | grid-ref selection needs unported screen state (T-0101) |
| 74 | `ghostty_surface_free_text` | 1268 | `GHOSTTY_API void ghostty_surface_free_text(ghostty_surface_t, ghostty_text_s*);` | implemented |  |
| 75 | `ghostty_surface_set_display_id` | 1271 | `GHOSTTY_API void ghostty_surface_set_display_id(ghostty_surface_t, uint32_t);` | deferred | macOS-only (`#ifdef __APPLE__`); `todo!()` |
| 76 | `ghostty_surface_quicklook_font` | 1272 | `GHOSTTY_API void* GHOSTTY_NULLABLE ghostty_surface_quicklook_font(ghostty_surface_t);` | deferred | macOS/CoreText-only; `todo!()` |
| 77 | `ghostty_surface_quicklook_word` | 1273 | `GHOSTTY_API bool ghostty_surface_quicklook_word(ghostty_surface_t, ghostty_text_s*);` | deferred | macOS/CoreText-only; `todo!()` |
| 78 | `ghostty_surface_inspector` | 1276 | `GHOSTTY_API ghostty_inspector_t GHOSTTY_NULLABLE ghostty_surface_inspector(ghostty_surface_t);` | deferred | inspector is feature-gated (D10); returns NULL |
| 79 | `ghostty_inspector_free` | 1277 | `GHOSTTY_API void ghostty_inspector_free(ghostty_surface_t);` | deferred | inspector is feature-gated (D10); neutral no-op |
| 80 | `ghostty_inspector_set_focus` | 1278 | `GHOSTTY_API void ghostty_inspector_set_focus(ghostty_inspector_t, bool);` | deferred | inspector is feature-gated (D10); neutral no-op |
| 81 | `ghostty_inspector_set_content_scale` | 1279 | `GHOSTTY_API void ghostty_inspector_set_content_scale(ghostty_inspector_t, double, double);` | deferred | inspector is feature-gated (D10); neutral no-op |
| 82 | `ghostty_inspector_set_size` | 1280 | `GHOSTTY_API void ghostty_inspector_set_size(ghostty_inspector_t, uint32_t, uint32_t);` | deferred | inspector is feature-gated (D10); neutral no-op |
| 83 | `ghostty_inspector_mouse_button` | 1281 | `GHOSTTY_API void ghostty_inspector_mouse_button(ghostty_inspector_t, ghostty_input_mouse_state_e, ghostty_input_mouse_button_e, ghostty_input_mods_e);` | deferred | inspector is feature-gated (D10); neutral no-op |
| 84 | `ghostty_inspector_mouse_pos` | 1285 | `GHOSTTY_API void ghostty_inspector_mouse_pos(ghostty_inspector_t, double, double);` | deferred | inspector is feature-gated (D10); neutral no-op |
| 85 | `ghostty_inspector_mouse_scroll` | 1286 | `GHOSTTY_API void ghostty_inspector_mouse_scroll(ghostty_inspector_t, double, double, ghostty_input_scroll_mods_t);` | deferred | inspector is feature-gated (D10); neutral no-op |
| 86 | `ghostty_inspector_key` | 1290 | `GHOSTTY_API void ghostty_inspector_key(ghostty_inspector_t, ghostty_input_action_e, ghostty_input_key_e, ghostty_input_mods_e);` | deferred | inspector is feature-gated (D10); neutral no-op |
| 87 | `ghostty_inspector_text` | 1294 | `GHOSTTY_API void ghostty_inspector_text(ghostty_inspector_t, const char*);` | deferred | inspector is feature-gated (D10); neutral no-op |
| 88 | `ghostty_inspector_metal_init` | 1297 | `GHOSTTY_API bool ghostty_inspector_metal_init(ghostty_inspector_t, void*);` | deferred | macOS/Metal-only (`#ifdef __APPLE__`); `todo!()` |
| 89 | `ghostty_inspector_metal_render` | 1298 | `GHOSTTY_API void ghostty_inspector_metal_render(ghostty_inspector_t, void*, void*);` | deferred | macOS/Metal-only (`#ifdef __APPLE__`); `todo!()` |
| 90 | `ghostty_inspector_metal_shutdown` | 1299 | `GHOSTTY_API bool ghostty_inspector_metal_shutdown(ghostty_inspector_t);` | deferred | macOS/Metal-only (`#ifdef __APPLE__`); `todo!()` |
| 91 | `ghostty_set_window_background_blur` | 1304 | `GHOSTTY_API void ghostty_set_window_background_blur(ghostty_app_t, void*);` | implemented |  |
| 92 | `ghostty_benchmark_cli` | 1307 | `GHOSTTY_API bool ghostty_benchmark_cli(const char*, const char*);` | deferred | benchmark build is excluded from the library; returns false |

## Config-change path invariant

`ghostty_surface_update_config` and `ghostty_app_update_config` are the only C
entry points that mutate a live surface's config. Both call
`phantom_core::surface::Surface::updateConfig` (the latter via
`phantom_core::app::App::updateConfig`). That function pushes the renderer's
`Message::ChangeConfig` **before** `IoSeam::change_config`, then calls
`queueRender`, matching `Surface.zig:1872-1892`. The raw write path still goes
through `Surface::queue_io`, so the readonly filter cannot be bypassed.

## 1:1 tests

The eight `ghostty_config_get`/`ghostty_config_trigger` test blocks in upstream
`src/config/CApi.zig:149-279` are ported one-for-one in
`internal/config.rs::tests` (bool, enum, optional-null, unknown key, optional
string null, float, struct C value, default trigger). ABI layout checks are in
`internal/mod.rs::layout_tests`.
