<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT) -->
<!-- Provenance manifest for verbatim upstream shell-integration assets. Upstream pin: c4b980bff796ec248a395241593779c5bfa08a29 -->
<!-- Port date: 2026-11-28 -->

# A15 shell-integration asset provenance

Upstream pin: `c4b980bff796ec248a395241593779c5bfa08a29` (ghostty 1.4.1-dev).
All files below are byte-for-byte copies of the pinned upstream files. No
upstream license header, copyright line or GPL notice has been altered; the
verbatim assets intentionally keep their own upstream headers. The project's
SPDX line lives in this manifest and in the Rust loader (`mod.rs`), not inside
the copied assets, so the copies stay identical to upstream.

| Local copy | Upstream |
|---|---|
| `README.md` | `Upstream: src/shell-integration/README.md @ c4b980bff796ec248a395241593779c5bfa08a29` |
| `bash/bash-preexec.sh` | `Upstream: src/shell-integration/bash/bash-preexec.sh @ c4b980bff796ec248a395241593779c5bfa08a29` |
| `bash/ghostty.bash` | `Upstream: src/shell-integration/bash/ghostty.bash @ c4b980bff796ec248a395241593779c5bfa08a29` |
| `elvish/lib/ghostty-integration.elv` | `Upstream: src/shell-integration/elvish/lib/ghostty-integration.elv @ c4b980bff796ec248a395241593779c5bfa08a29` |
| `fish/vendor_conf.d/ghostty-shell-integration.fish` | `Upstream: src/shell-integration/fish/vendor_conf.d/ghostty-shell-integration.fish @ c4b980bff796ec248a395241593779c5bfa08a29` |
| `nushell/vendor/autoload/ghostty.nu` | `Upstream: src/shell-integration/nushell/vendor/autoload/ghostty.nu @ c4b980bff796ec248a395241593779c5bfa08a29` |
| `zsh/ghostty-integration` | `Upstream: src/shell-integration/zsh/ghostty-integration @ c4b980bff796ec248a395241593779c5bfa08a29` |

Port date for every entry: 2026-11-28.

SHA-256 of each copy (matches the pinned upstream file):

```
b8f8dfb49e63aeb94e09b962d0be6cceac0c1434baa4678ea9aa4dc00a048d80  README.md
539ce1317850120403b85b3835c0bf92ee9b36b886101066c0ef643ac910db48  bash/bash-preexec.sh
72e326f633b9e311997be0b5492d28651822bc72b404361d196cac3fd17e31f6  bash/ghostty.bash
9fb49e9e885e45fcfbb0c41827ee68e65fc397f84b2ff2c72b1221f20070e7fe  elvish/lib/ghostty-integration.elv
d78d03a5f602cd95eb15f7310ce42c96c560bc28dec37a792576535eefac8bf3  fish/vendor_conf.d/ghostty-shell-integration.fish
304bee845de6794082e13f8555aa207ad32c3c81ebe2d8d7db161e76e02ea092  nushell/vendor/autoload/ghostty.nu
c2a73f255d55fa2a7e8de37c6af3f8a9425e4bc5a65efcf261acea4c6bf43595  zsh/ghostty-integration
```

## Tests

There are **0 real upstream Zig test blocks** in A15. The 5 ``test "`` hits
reported by the BASELINE.md counting method are fish/bash shell syntax
(`if test "$..."`) in `ghostty.bash` (2) and
`ghostty-shell-integration.fish` (3), not Zig declarations. Coverage is
`0 / 0 (n/a)` with no waivers. The Rust `#[test]`s in `mod.rs` verify that the
embedded assets are non-empty and byte-identical to both the pinned upstream
files and the on-disk source copies.

## Note for the orchestrator

`upstream/src/shell-integration/zsh/.zshenv` is a hidden dotfile excluded from
the authoritative A15 inventory in `notes/area-map.md` (7 files). This card
copies exactly those 7 inventoried files as instructed; packaging the hidden
zsh dotfile would need a separate inventory/card decision.
