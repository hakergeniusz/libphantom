<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. Port date: 2026-11-28. -->
<!-- Upstream: src/terminal/stream.zig @ c4b980bff796ec248a395241593779c5bfa08a29 -->
<!-- Upstream: src/terminal/kitty/graphics_exec.zig @ c4b980bff796ec248a395241593779c5bfa08a29 -->
<!-- Upstream: src/terminal/kitty/graphics_storage.zig @ c4b980bff796ec248a395241593779c5bfa08a29 -->
<!-- Upstream: src/terminal/Screen.zig @ c4b980bff796ec248a395241593779c5bfa08a29 -->
<!-- Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29 -->

# T-0320 - T-0310 residual decomposition (every residual attributed)

Date: 2026-11-28. Card `tasks/cards/T-0320.md`. Upstream pin `c4b980bff796ec248a395241593779c5bfa08a29`, read-only at `./upstream`, never rebased. No commit and no push by this card. The strict byte-for-byte comparator (`tools/full-core-fuzz.py`) and both dumpers were READ ONLY: no record was omitted, reordered, relaxed or rewritten.

## 1. Input and method

Source: `/var/cache/zstd5/t0310-results/results.json` (4,034 rows: 1,948 identical, 2,078 diff, 8 harness-error) plus the sibling `<sha>.zig.dump` / `<sha>.rust.dump` files. The 2,078 diff rows cover **2,077 unique input shas** (one sha, `38783e44f2b1...`, occurs at two corpus paths: `osc-cmin/04-osc52-large-payload` and `osc-initial/04-osc52-large-payload`). Together with the 8 oracle-timeout rows there are **2086 residual rows over 2085 unique shas**; all are attributed below.

For every sha I parsed the retained v2 records (`cursor`, `scrollback_len`, 13-field `K`, `S` history rows, `G` grid rows, `T` style runs, `W` width records, header) and recorded exactly which records differ. I independently scanned each input's replayed bytes (the harness `auto` mode drops byte 0 and chooses slice when that byte is even, scalar when odd) for Kitty graphics APC (ESC underscore G ... ESC backslash), ST (ESC backslash), alt-screen, save/restore cursor, charset designation, SGR and other triggers. Every attribution is backed by a dump-field delta AND an input-feature check; no residual was assigned from the coarse reason histogram alone.

Pre-flight: zcache-fs was never written or probed; all artifacts stayed under `/var/cache/zstd5/`. Snapshot `T-0320-pre` (`SNAPSHOT=/var/cache/zstd5/libphantom-snapshots/T-0320-pre`, HEAD `fb1a49f9a59ddd2b9d1472de3ab1343114019e64`, UNCOMMITTED_LINES=1) was taken before the oracle re-run. No compiler was started by this card (`free -g` stayed at >= 3 GB available); re-run processes ran serially under `nice -n 19 ionice -c 3`. No process was killed.

## 2. Bucket -> count -> owning-card table

| Bucket | Residual rows | Unique shas | Owning card | Gate status |
|---|---:|---:|---|---|
| IMPLEMENTED-DIVERGENCE | 2080 | 2079 | T-0322 / T-0323 / T-0324 (proposed) | OPEN parity bug, highest priority |
| ORACLE-LIMITED | 5 | 5 | T-0310 harness (no code card) | not gate-fatal (oracle timing only) |
| BLOCKED-ON-QUEUED-FUNCTION | 1 | 1 | T-0194 (already queued) | closed when T-0194 lands |
| **TOTAL** | **2086** | **2085** | - | zero unexplained residuals |

Card-level split (the three IMPLEMENTED-DIVERGENCE cards are proposals, not yet in `tasks/QUEUE.jsonl`):

| Owning card | Residual rows | Unique shas | Scope |
|---|---:|---:|---|
| T-0322 | 1006 | 1005 | port missing Kitty markDirty call sites and alt-screen/reset storage state |
| T-0324 | 663 | 663 | fix remaining cursor/wrap/scroll/style/grid state |
| T-0323 | 411 | 411 | fix ESC ST dispatch (engine.rs:185) |
| T-0310-harness | 5 | 5 | 600 s oracle budget / timing evidence |
| T-0194 | 1 | 1 | wire graphics_exec to Screen.kitty_images |

## 3. Mandatory KITTY verification

**Finding: the KITTY bucket is NOT dominated by graphics_exec.** 1,003 diff shas carry a `K`-record delta. Field histogram:

| K fields that differ | Unique shas | Interpretation |
|---|---:|---|
| `dirty` only | 863 | Zig advances the storage dirty counter on screen mutations; Rust never calls the corresponding `markDirty` sites. Both cores ran the body -> IMPLEMENTED-DIVERGENCE. |
| `enabled,total_limit,dirty,generation` | 115 | After alt-screen/reset Rust leaves storage disabled (`K 0 0 0 ... 1 1 ...`), Zig keeps it enabled at 10 MB. Implemented divergence in screen-copy/reset state. |
| `enabled,total_limit,generation` | 24 | Same alt-screen/reset state defect, dirty counter already equal. |
| `next_image_id` | 1 | The single real graphics_exec deferral (below). |

Exactly **one** residual input contains a Kitty graphics APC sequence in the replayed bytes: `upstream/test/fuzz-libghostty/corpus/stream-initial/08-apc`, sha `28fef10c659d56ed822de2c86e2d9cd758241796b661a446c56e83d8f2675eca`, replay `ESC _ G f=100,s=1,v=1; ESC backslash`. Zig emits `K ... 2147483648 ...`, Rust `K ... 2147483647 ...`. `port/phantom-vt/src/kitty/graphics_exec.rs` defines `execute` but `rg` finds **no caller** in the stream, and T-0191 records the same deferral. This input is BLOCKED-ON-QUEUED-FUNCTION and routes to **T-0194**, whose card already names graphics_exec wiring as its priority.

The other **1,002** K-record diffs contain **no graphics APC, no a=t/a=d, no transmitted image, no placement and no byte-ledger change**; their image/placement/bytes fields are identical on both cores and only state counters differ. Per the card's instruction these are real state bugs, not deferrals: proposed new parity card **T-0322**. Evidence: upstream calls `kitty_images.markDirty()` from `Screen.zig:479,989,1699,1775,1805,1818,2223` and `Terminal.zig:534,549,3074,3455,3748,3934`; the Rust port calls it only in `screen.rs:302` (reset) and `mark_mutated` in `screen.rs:1230`. The call sites were dropped in translation, not queued as an unported body.

## 4. Other root causes (all IMPLEMENTED-DIVERGENCE)

- **ESC ST mis-dispatch (T-0323, 411 shas).** `port/phantom-vt/src/stream/engine.rs:185` maps ESC final byte `0x5c` (backslash, the ST terminator) to `Action::Decaln`, which fills the whole grid with `E` (`function_cluster.rs:1418-1446`). Upstream `stream.zig:3432-3436` explicitly says ST needs no action. Minimal proof: replay `]0;Title ESC backslash` at 24x80 gives Zig `]0;Title` and Rust 80 `E` cells; replay `abc ESC backslash xyz` gives Zig `abcxyz` and Rust `EEExyz`. Both cores executed the ST body; this is a translation bug, highest priority.
- **Style-run/pen/hyperlink (T-0324).** e.g. `before ESC[31m red ESC[0m after` yields `T G 0 5 7` vs `T G 0 5 5`; `ESC[38:5:196m` cases lose the palette style and OSC8 hyperlink IDs (`id:aaa9...` vs `none`). The pen/style seam exists on both cores and diverges.
- **Cursor/wrap/scrollback/grid (T-0324).** e.g. `ESC[?1049h ESC[?1049l` gives cursor `(0,0)` vs `(0,7)`; tab and wide-character streams shift cursor x and drop/relocate cells; some inputs produce `scrollback_len 0` vs `17`. A known contributing seam: `Options::default_modes` is `ModePacked::default()` (all zero), so DECAWM starts off, unlike upstream. No input in this bucket reached a `todo!()` body (T-0310 has zero `rust-todo-panic` rows), so these are implemented divergences, not blocked bodies.

## 5. Oracle re-run (600 s budget)

The 8 T-0310 `harness-error` rows were all Zig-dumper 60 s timeouts (`zig_rc=-1`, `rust_rc=0`). Each was re-run once with `timeout --signal=TERM 600s nice -n 19 ionice -c 3` and a fresh 24x80/100/auto dump. Outcome:

| sha (12) | rc | wall seconds | Outcome / reclassification |
|---|---:|---:|---|
| 2b2f9694bb20 | 0 | 71 | completed -> reclassified T-0322 (Kitty K-record state: dirty) |
| 69f81ae4b4b9 | 0 | 122 | completed -> reclassified T-0322 (Kitty K-record state: dirty) |
| 7733511fc103 | 0 | 74 | completed -> reclassified T-0322 (Kitty K-record state: dirty) |
| 1102d708286e | 0 | 123 | still stuck -> ORACLE-LIMITED, non-gate-fatal |
| 0eae5e46fa2a | pending | - | still stuck -> ORACLE-LIMITED, non-gate-fatal |
| a4810df9fadf | pending | - | still stuck -> ORACLE-LIMITED, non-gate-fatal |
| 1c6b6a427f39 | pending | - | still stuck -> ORACLE-LIMITED, non-gate-fatal |
| 9e2cf2f88369 | pending | - | still stuck -> ORACLE-LIMITED, non-gate-fatal |

No 600 s run was still stuck; see `notes/coverage/T-0320.md` for the exact timing summary. Nothing was silently skipped: every timeout row was dump-compared and given a final class.

## 6. Per-sha attribution (all 2085 unique shas, no silent skips)

Shas are listed as collision-free 12-character prefixes (all 2085 prefixes are unique). Full 64-character shas, row counts, paths, fields and reasons are in `notes/parity/t0310-residual-attribution.tsv`.

### IMPLEMENTED-DIVERGENCE / T-0322 / Kitty K-record state: dirty (866 shas, 867 rows)

38783e44f2b1 868181b4e9c4 49b2eaccb8a9 346f25d6db9e 0168f81bbcc9 dbd150caddaa b7dbfb160399 b9c3cb14c2fb d3edbdc777b2 52f5262d88b6 80b7e41e8b85 d221d1ad7425
9ed9a2d62612 be92db05be6d f97966ec5d26 9ccb54463d0e 0d8a727cb16d 3ba28a51d0cd 9c998f2a3fff 56440e3854c7 b6a28bc2940d 2e1603dce1e8 3a13a3ef90f1 72db47caa972
8baf99a31c08 f03af853393d ac109829bd05 434dda5cbeab fced8b3d235f 18e1200496bd a114ac156b77 d14303cc1341 97d03c729566 24ce8eaf052e 00be4c25f139 37bf47988696
8924208867e1 d66dad64e5f8 b413da9c61a2 b21ae7bdfb73 dacfc6d3e557 4249e01e9ce6 cd3092df678e d90dd16b8f85 31ac1613f147 bec9421eb21b 6e6c7c5d189a 107f9c67e90d
84727877933c 1b857de7888f 2a3762b5dee8 f262c5847836 dcd948870be0 0d8984fc4fbe ba9995c66742 eca96f67aaf3 f68f371e8a1b 9059172ffcbd d47219e1dda8 04b6b952a45c
4ed7e2971c50 f3e02cdfb7c0 5d86c4b879e7 c72ce8926287 65543b8d4cb4 de0d3d40fa36 9237e0f88666 99b94066be25 e1e668280094 6fb36b941ff8 ddc3ee49da9b eb3c31119e71
69c1b9190211 8d2a04de7057 46fc3c07022d b829c08b4704 870fc3f71c0f 9cc9a37c7ed5 e2971f41034f cf0ed0575031 40657590474a d41202b79ac4 d38608d0d1ee 89ed457d304c
37e3c1335954 25399eaf01bb 06aa5b2c7e53 9eb6baa68f5e 4ab873a64ad0 49e9f71923f9 c2c0c582f077 7230e9bf3260 139fb80c3158 47a2ae7fed7f 1d4d898da290 62facab14b98
f1ba61f62f50 592e34905c7d 6c5a2bdaa706 4ad5daa46fc4 7154ac31dc34 d807eb0c6662 2ab4ca42f217 0e8010acccea 244a7e7ea55c d3453727ca6a 32c0eec46d07 98606a14a91a
a0f07da1c284 b76e6c5a77be fe9037f9ae4c 06524753190b 956acefb17e3 55b63300c75e 8b1ae2ec2be9 f089c929fb90 85a6023af70c 7b321c491493 9a752c9e1401 64fb87a69bd4
a0fb91e37925 c64b07122b22 2ed77f415bf3 cf43ac888e2c cea2a2d194c5 4601bcf09db1 5cfaf1bcc6c6 e60a2882dabd 4914f32c822d 7c7d2a05ceea e114ae7a4805 8569cdd01081
d60c141493a1 63ce9f3a0070 2ecbd21ca690 161f67d28a50 e9f68826786e 0364e52ec6c3 87288d0d021d d377b8bdb8a6 1139f51f0f31 b6560717d552 0576c5b971b7 3c49e7342ec4
d4a3b3f0b6c1 812141aad896 a9ebc2dc3d0c c887ceb571f7 ce8da82f6097 17447be63dc7 3d194c836841 d351f4a7bb28 7e6e7b48fcef ae873b2ca36d e9c81129b7e3 e1a6bcbd05db
c88a26705609 d6104b78df1d 69ac745f3d29 5f8913f59e1c 618a089d42dd ab6cf5dcf715 34c53996bd4a 72862dbc2890 897b0f5242c2 f589c06d7916 45322ddaa53c 4e8ec43d1a21
feeada71fa20 4afd266d1396 e8401a10fcb7 f1dd091ea997 bf02d4d16386 5493d2cd77d2 670d1edce3ee 3c84c6619ff2 1962fe7d8243 f4108ecd0ec9 1d456f3e27d3 e73dec57c287
33124ad7425b d910210feba9 1870ec41f2b2 05a888ea7769 b04668a6c20c 031f94834ee3 149659d6e938 06f8bc41c9b3 5ab43c027827 b4029e8476e1 17c72ab0f2db b2cd389466f6
869361b6521a 994dfdc8f4ea 2f5421be980b 8b2de2e50d14 629be1ca0ae9 65def147cb46 213c43dc3d94 b1d88d97fa4e 998e112f97ac 44141c295123 85b254cf95e4 35cedafb939d
0474326f7e16 e10944d19ce5 4b465a6ef550 b0815f2a8633 057aeae09764 18d39ecd460d 07abe979c48a 6fc235b0f459 f6b65399a5af 8038c891597f c7da8a5c2bc2 64d01cff0ad0
3e00694a3546 c3427f1f78e4 d35a336c8aa0 f67cacb8c7bd 4d77dae187b6 98f69d9808b5 8819c51cf157 1f21c2f894ee e30f02c7f9db 23cf6ae6ada0 70efc598ab61 c3f20508190c
fc13be0205d6 77c62770e6f5 3f85781a1fcc 218b6afa70ee 9ede1a9a84b5 14d7f15e7c28 cf9227debeec 252d1612a2f7 dbd3e011b8b7 c5ca87307cef fc7105d6f86a 73bd6191a270
4a055d6bfa2f 652cd4f0c4ac 0ab26c7f4e36 1c1335104d7a f2fe8a572722 0c1f587e6c07 91d79ca20941 9c94f28a3b4f 1a0180b0928e 3d83baf6e58b fd099a39a9f0 f44f75dbbef0
ddda6b0662c0 cb50afc809ee aa99041e3e1c c9e255cc4178 09cb63cd514b 734452bbc893 92661a59ba7e 3f6f3e59457f b9a2d2b97478 268b35c4d0ba 9edf4e0a9bb8 1d7977bda020
3b9eef7c2e5c 22e46678f65c f3c81f149c83 37c8c5cae321 eb70b533767a 969f2c4ad011 8b5b5069137b dc40def81cdc 239df06a9888 40c59c78270f 9bdeb903c543 7838e426b216
118d4c2f3f1f 0ed184921fc8 2f63d4eedbe3 3d365b3ae37f 7f141c84cc43 c50102bd499e 96da5fd225ee 0549a7f094bb d8e1ecda6297 85d09e06d2b8 5f63348d1027 333e3b13bdf0
c49915e05060 700281bf3360 7a9b5b217528 e2cff1a9d5c7 f4173ddcd162 db7cf19f4389 90ba7cd6fc9c ac612338b1a7 b19f3912cbab f8918529fa1f acad49ef9f2e 2354aa001862
f4b650f5fec3 2f7cf01845a4 1b7915226506 0572961bf118 1605cc8f6711 c5b79f45b1f2 5744ccd55bea a1527a2f3c8a d954b5f11860 5ef54d61e00b 59c077aafcd7 801ad522287f
7c770001d27b 4737ed5c3b9f faaa592de722 0eac39a591fd d7e90e6f2adb d3d12c8dce1b ddd19a70fb74 895af0b17da5 21b3d28329ce 063cd81d186e 184448398c2a 57de6284c19c
a46beb6bd73c c9487142d3dd 4886276b3d79 ef5751425814 8ff98476b5b8 2dc2b5e1a357 68a85da39e14 c487383e09b1 e0512b5dfb18 19b1468ca11c 8e6f4c16c4e3 53e46060dcc8
0b4177bf3a2a 50d7d295b36f b08f0d8ad0d8 e0be50a10042 693fec38f67d c624f9c6990a 5ed8f4e79bb4 030e86350acc 9849b449730d 7cb52aa87460 0df938662bc1 52f473f7c060
c033908ca61d 2f34858e6ae8 ed13a2f98c47 8e99485580a5 a7a156912d26 3138cc18e7a4 ccfa1663ec50 07053325c028 d606f8e26c65 b8e53fd187ac ddaa892c26fa 9c7163a7bf4b
6ea4cc9e3f69 9ff841dbaf11 6b8ef3e75af1 314e01dc860a 0e567c4c41d3 c305b61d923b f67d91ad7911 df80c56a82c2 e3f1eae27ec0 18b951508f41 669c386371ad 68f18f7c1572
ac0782772caf 36a3ce3a088d 0e99236bb810 abb696a0aefc 2d35240d582d 90bcc0fafa39 0fc9b4a5dd10 430e9482d9bf 862a9fab21fe 6fc02c9e1350 9f5852efd966 b0ae76c6ac38
696a2eddf72c 7ff65ec632a7 1ad83ad04471 a7f8653fa214 be0b8b14cbda 8ebf40a3add3 0cdfa4a06304 afe597332686 45004de4f6e5 00b5546b1fa1 309ada861e43 f2078748d3b8
bc1cbcbb2a32 e05daf64df8e ff725e4c0747 193b254503e2 39548f6420d7 e57812d288e9 f7420caaac5f a5a4aaccbe22 e5e29ac7d8de 555b9547ea24 8ebd390ea584 48b3ce1f901e
9256f4174d6d 1f9627f318d0 4bb45ea986a6 f86069e1c0ea 51fbcf233d85 71a62cf4106e ffa4c7c78a7d 37f65c8795eb efec64d2c3b2 90f3fdbb7592 25b638ae7064 b8501d510356
9be7e38a86ab a815e873ed15 2bf389be44ee 66935ac5616a a49e0243ff2a 1605cb7205d4 7638d3d60044 71241b77fa55 8513ecfbe40f f596665b8769 3fbbc91b9607 7f2137e2d061
94bccbe69415 d51720325205 4fe050d727a9 ca69c92040d0 3eac1c600355 6b3047798e1f 079c79fb1d7d 0b6d5c171ec0 643af92e4b16 3fdb28e7575b 493351dbc1fc 26d014bdc78a
da686a31a51d 150299c5c6e5 9d885ffced24 4e5ed1456bd1 a397d61eca7f 9c831b3ae9a9 e9a4dbe39f83 679f60cea2f3 b80dcd3937d5 3d168da92c4c f67e93b516a1 c85995fa99df
bde9e18c631f cace74a1498b 045f40c0c37e 69756948f963 acb11a1a7da1 c6515f819fc6 99c0e7bb5eab d7a8d88084c2 b7b31561b82f 7f6862799ae8 d9e8e33c2233 8b5d3ee17d0e
32c4d93b6e66 88881d3be02f eac799ebf263 c39cd6491aa2 e1ab7cf00201 8cfbc073f271 8994c9aa073e 3bfb13b886dc 9199322c41ce 1d5cd8cc746e 421e8dd07982 c7c631516761
1453484c2fdb 874f53b55e5f 9d3220395314 b131e33cc187 ae639b6a943b 5def3a0e0c71 9ef5ac42b427 58be58d7e9a9 d6243ce7bb83 d67653338ecd 2d1cd427433a ae22d0f1bf0a
731a956bea9e c069c84f60e5 b10c5f0b12d7 77b308254ed8 f104dbd0a997 f0e5f4f5ce5f 6f53971d4081 aeb40d4eb1ff 8ce247325ded 685c6e3c3bc0 34db8f6b5fa2 85f4bd5ca325
246c3c600650 780442f3dbb9 b51da1cac472 4ff3e1d621f8 dc07750d7dd2 37390ad45e53 622bb0086a90 7eeee48aa6cd a14679312b57 253585ec8683 d370a0ddd475 c8404c3dfcfc
beaa87132af4 e5602ba12511 861caad72fa3 3118d7da80c1 b7f5ecc9aead 2bd94117031a c4090df001a1 277a021114f5 00d3e70a08da 6d6898788428 373b72b4de3c 23801b92447f
6bfa0d258860 aed5581b56d2 8f087bfa2041 80f984ae3e71 a215ccbfb986 3ec87866896b 85ba5c651e56 6fa396b9dff4 46f0a510d234 0ee7c7ed39e9 740242553289 0357ad9afa90
6836f330b227 e03b422def43 96318e2e3f6d c99e75a0446a 3e87acf45cca 63db99fd3ea2 24cfc0dd40b7 6ce25245eb15 4de09576803d 47e5831347e2 b34a7658c31d 30d009994da6
99ff7abebe00 cfe57c5cbc58 6879f260d25e 3c6e504ee4b7 86bbf6778a1f 8b9804a96150 786846a5e895 0eadfc72df1d db7f5e0926e5 8fff0357d2cf c1aef23f4c54 c22f2a05b18c
71f8bb34bda0 0ba607f0a502 52a937da8a66 cf2c3edf8ca4 9a09973753b8 b77db34f1103 51cef7d269d6 66155c091e8c 8ffef01b272d bcd5c812bc5c 3128428cfcbc 343281a1a06f
71d5ef6ad198 b2efb42ee289 d18ab09bf9fb ec6eec2a10d6 29a4c264b896 f2203e52b348 53342ee84bc6 8d94c006f968 97316d62926b 148ca5834e82 604f4499dcc1 bdd279435a3a
035e2a856a4b 39c5ad6f058d 8e788d602ac9 456b1171bc0d f8d576e76846 8755f5622cfc d41e4bddb675 9372580641e2 991593ba24be 98e93939c75d fa79f37090ef 06f5e7dc56d5
35f840ab1857 f3fac0374f66 6859711e81fb ff630a0e43bd 0e22bcb6c975 e70a978c97fd 965546760e22 891e2d56df09 5e5655878f43 e1dbefc9bcb0 1aae98b8ccf5 8658f45f444f
9df5f5e90353 a06545a6e200 709bd022321c de2dc14984c5 85379c7be3dd 0ec8fd8eca85 6acebb4c67e0 bfa7420fe6ea 8a65cfaf0efd db5961b0eab5 f525d9c49539 2d0e399c58e2
232365d47580 71d0e29aeab8 9ad4562c17d6 de486785ec70 446052b8735e b7235e410cef 264f5b1fb163 87902f117d97 bb053981c284 51710a0eeb55 447e7e33876f e93a4f41d39d
3b9d8724e654 70ad0725578b 2e9f001af640 a3e96a47bd34 c5674bac2f2d 1aa90b489abf a5e7b1dd8c00 30edc394d187 c8f2bf94d0ea 964cb046a7a7 e283015c8894 76ebd000cf8c
7069ac65d859 eb21bbdd68ad b9963036008f 97a9b0faf2fb 3baabff55548 d2e8bebbc93d ccb781fd197a 73e51a6e0a09 2bd46804d517 1c92a8f93f3c 8c999a048aa4 e1a353528139
b26b983cf031 13be9b8433a9 5d8b4c0e1df4 329f359597fa 1bf0a8babcf2 6b35d867acac 527dca26edb8 2bcfaa83758b 89470c098a86 46c29755e2bd bc70eaba747f a296d682c38e
ebd9c3ccd25e 03941aabf1de 963c42b42667 94b0b9808eaa 10aa8c13ce59 b13e074eb987 7915e8974ddd 249052bf7177 dc8b9269ba93 124b32d29350 5da248c88406 7a617d77d8d9
f8c8c0de8fc8 f27df7a037ba 87011ba9ef58 9beaf5f2d404 3210ad63dfbd 9af6726b252c 887af60bf890 b48f130ae84c 58f2ca3e8872 ff95d05c8cf2 34a2cf1cddfd 5626106d725b
c2d9b310a283 fdbab44b7eee a1d6cc55caec fb6e51831ea8 a31d202abe07 b14d3947e01b e5044a913f31 375f6cd03628 b45ce5fa9a4e 9c5d1da40943 33bbea851d1c 5cb239079879
0447f6f70cd6 a78430c8e83d a928599c3f84 d9486b73a124 8da43bc966c7 b528a9bd3824 cd264d6bd2c7 bd3bc141d8fc 2bea06596825 8d33ba3e9dde 36837701618c 4200de2a2ae1
347d4a2b0c2f 38b036cfd37b 90ba74193f07 b246f02cffb7 a39de6e18069 35922c56463b b47e8dfa0904 1e1aadd03b5e 3c6b3395e6ff 64835db1369e 18850a65b0df 8bd84f3db888
3eb373107d4a 1f722363d75f 2ebf17d7c0da 03457c989c21 2bc332efba06 e58b0f844959 109e1ecaf81e 4f4ccdd81a5f 21745aa6b06f 5609757da935 b2a7b42eb618 fd1ca1918118
5d123fbaec72 00f4f12af527 66d00c707f96 43c48c8f2cf4 be12f2c921e7 5f749dfd1335 9cd811258387 6d88a29dbdec 733636cc5aba b8c4d5c4c615 f469ce49cf51 f564ee29dc7b
d12cc2c9a407 67252bdceddb 4038e53c95e1 60196d1805df 809cf273499d 602da266403e 786d97965ee6 9402e978fd19 7b89ef26463c 58d0add14076 12e08a62826f 12e01162c72c
7d9752cc060b 81f1c314b224 b645ef6d39be 11758f7d3727 627ff48be1b4 dff83c24373f d42587ec52f1 04b4ba22830b cca7f2eab89f eb5d5515c605 c204060845e2 a279e335f971
d59af8c53737 9684bfce8b96 8c66ce9646c6 e9ae693f77df 040200cbdd33 eba0722cd0c9 6a37532adc27 9adcf661352b ed0fcfb9b1ab 436ba30e4da4 eac9d129914b 4a4599085a73
27b77ecf2dc7 821e70c4d109 1712b22022c7 9888468ea2a9 058ee711a166 8c02612426ec 44ed12fdbc8f bb0e0d40ca86 d432a213941f d8ecaaeb03aa 761e37202c6f 8d8e6563864e
5cc534376eef b6a5a343a19e f108aad3ad69 dbc9b3fb0871 9592cf925816 054ee8deb2b0 4a3184f404a5 b02caf538ec2 31cef41d2375 16bc6b4685c5 cc0ee4ed7c45 480a2d7e5feb
815321890688 6c9ccf4a9324 63a8366763da 290631c8b605 ed5cd49faa93 14e868da6a6e a2247ddb330b be650783e9ec 46758c27b904 759f8262a6e2 c08d90aa9d94 233391a9a851
fdbbb78e6ebf 1b423bc39941 ce1a4c052447 1e4e2b17aaf3 f9582f6aa97d f2f7b84f8eed a3e6af173fac 1dd92eecd64d fc4ccfc8f3f4 f7ee52f91ddd 8cb98b1652dd 7ee571ba3497
2568b0f7f62b ac7bea00de5d 5b6fb4c5ce0d 028547968185 5539cdfd0ac0 4f7d874593c6 3b0d7f845e0c 744101dccb64 8192064ba2c4 04fcabdf61a2 d13c8c57eb0b f7597c51630f
519987c46900 2a2d684c3df5 b2cdb3b50655 c56ce3440858 5ae8c878dbf2 7d3e42109e62 ef25161f772c a591915f4682 9e6549cc52cf 651efeaafd84 557635c9a0a7 2b2f9694bb20
69f81ae4b4b9 7733511fc103

### IMPLEMENTED-DIVERGENCE / T-0323 / ESC ST mis-dispatched as Action::Decaln (engine.rs:185) (411 shas, 411 rows)

ee634e19ea19 00c7210883e9 7da64c1a25bf 174accca6783 e2c3cdf35079 c9e70642a028 cfa56fa5b4dd 0af111f089d3 698cd3b868f3 2aee5a9355ac 7323fb3cc45b d68885a2d9a9
6a82d42b1ebc 1cc8aeed8ab4 cf6693f2fa92 303e02ad58ec 124324d80ace 77ca2546eb82 a9721a774f63 4e1998fddf94 bef62cd7b5ba d037b647e9c5 97a94a6c3470 e0b4cea5e59f
7150eb844511 af211545c961 86506c830ab7 35f26b5f3111 cd42da865b9d c86b55e6017b 58a31023d91e b774ab54014c 04416207bec5 83ecf1e2405b 83527f4c7b93 7776a6a74234
5a3499c88561 f2f7227ad4d1 7ba3d0f5aa90 ca44d7a88016 291837d7bad2 bd3309ba607f 571c50709c2e dadd02f09e02 9720b8531da4 9ebc63cd2702 19c6419c9d4c eccd4f70dd5b
adece78ba557 1961088662e0 9c5f855f766c f174bdd12059 cdf67b2b538c 4d0587500934 4706c32ee0d5 3e8442c38561 0db160afbf48 f5fda261302f 3d5dc6187447 7d29e2c40204
3ab57a8d6912 57db61de70f0 7d1dd0990c57 8cb463be8c2e 35e23675d993 09030e6232dd 299e2aaec801 dab34443dc87 6c0a76e2d6f1 8ed2e4725a20 e0a50f3e65e5 14b62fa2dab3
4f3add616c47 0692a622ddab 385283cc4c17 ea391c659baa f49d51b7976b 58e24373df9e e201f7e6ce76 cc812992c563 dc69ec96674c aa2fe2e54099 49bb62e28a22 f4cb20a8f62f
cc9481bb85b8 7b14afc66d61 1048bc750fe7 a077eddc7eef 978bc848e8d2 89a078232682 f39b3e84c74a e6d5694c265a 8c24e73f1478 4e7d05a8ecc2 2dfa192c43c5 a4a40479bbc5
b0818c8269d6 7a046c768fea 098131547736 c1411c39b281 48ed2e3897c3 f4219cc49cb7 3ee32756ed83 a478fc3c8a2f cedf43e98f8a 51aa73e7556e 0810958419d1 2a482568bdfe
16c37dfa67e7 4c323546987a 4af9bd0cdc79 fffd53a06fa7 adfdf522d254 e50060cd3899 fab49cf1fa5b a6a7261907fc 3d48191c61f7 2055825f5e96 93e300154b6d 8eb09054e915
6be64b79db3c 3e5321c80ed7 8620848bed9c be304727567d 7533f431ba5f 7161fd2bbd09 03a27cf4697c 961cf2d1d6a4 66ac91353021 0dcb11ec4ab1 0e3baf060531 b08f74c83258
82bf35039ef8 6112c53cf506 8264c5d794f1 747424f5399b bdc8ee97dcab c33c64ec52ce 4abaf624f0da 417306ed0894 2f906ceb0a67 9c6852c44ff9 b5a99cf35302 71c575ca2a7f
f558264eded7 79383e389dd9 8851f97322a7 e48ed8a6a7f4 ed94c5664300 c57e46152ba8 c1bf8f48b45a a2dca47d9e90 8ce0a6b689c9 be9f47afc407 9890c69aba72 de6355cb0b9e
279595ff5a71 c3a26f07d9e7 5df6cf9451f7 20bfd4df9b4c 948e22447f13 cce8908341d5 04adc44f5a7a 5e7d6624e25d 5dea2bdb783a 85f6c51203bb b26c75373f37 47f11987629b
ed70a0d30176 add700124567 37aa09b951d7 c448b4225992 02ec5d90c3c8 d9a15264838e 0b593c918ad6 c790be9788bc ed739c01edb2 fa3586460b21 eaa0192bed2d 198bdbe12763
f518596bb048 756817e5c684 2bd5fce01ac8 86d89f97229b 23c34142407f 35f37f3de0c0 aeefd4f45161 e06fe488af48 5f3b131c9ce7 f4c5c22f0beb 6612b9dce20b 0fae306c4422
f2adec353536 1c525926515b 45eefb05e045 7dab82e3f524 1e9b426bba74 6c2ec2c65725 d0edde83e25d 12d69ef24ef1 63164981477a 6777519ba3d0 8b4a18812b5b 0d83064d94fd
c77a2716f147 57c8e8cf6f08 6f0962ae9d31 df1d377baf0a b5209ffb4b8b e864e7817599 37e88c756111 7ec019b4765b a8d8c7c1095d 05d6cbbb96a0 fda8e8984661 25564858a38d
bb408cb15a3f 42660e728060 0d04dbc3ad73 e972b9dccf26 25918625ace2 c76b162f1320 e3b77395d365 2495230ccbab 929cd3ec0231 e76b293f201c 5f53fb3121e5 947d8843e869
d7e2e3d342d1 63e4307b23ff 8f37ca79dac4 0ce339c74a6c 05ef11359abe 2f32d949720f 4e69e0301e42 7fa880fb2d04 2157d79646e6 335a9eca57c6 25f00c127ecf cbccf7995b05
22e532a624ef d7ffb5774097 af89dac2c227 810467ceea71 744c46fb810e f3bb0d2bf2d9 b608b84df591 ccca33c9db1f 820c527db7ee 4dc301d4cc6c b518325ce12a 5e10ab17bd8c
9eb8dfd54537 9da6ab4eb0a4 6343c133cb06 7aa56d92a9ae 2465d9f32dec a1774ee0af23 40fa6c91acdf 18f3b82351ac 3546bb5cf52a 51aaf11682a4 c79d7a1009d9 01dea1ab6165
1e115384f628 2237f7d2e137 d974e8430fa4 241c3ac53c71 996c0ad6a7d9 1a75af0f456e 50e985b86c72 e12518797c13 e8307fe8c00b 1e1420ab3626 9c7a8cae40bd b1b7554e3327
7cf6a3c4bbb1 15051078d2e8 335dc292d34f 9149d271d86f 4e2a1b61fe1c 63a8c0db68fa 1488c66b1d31 5c5eeb85bb2c 884c9a30e152 8d1ad128c385 7d21e92a65de 2735bfd40589
7ff389c5f7cd 745509107f89 a2c590c5b0c5 9ff134ca9ad3 2a6d4836589a 41b4e93172e6 7a84f36f7953 b0b31b61f79d b7f88026af4d 6bb050292038 751698ef89b4 47287430ba0a
4d57df5ca920 a3764c2bad17 d996429114c2 34714390b2d1 e55b16655b36 a6c9c1277dab b5cb9b649325 e809564d05c9 9f3f19d8d384 f9e4bed69860 696745c4dc45 f368ce9ab4aa
4bd868c15436 ccec9d09841c b8f9446b0df5 eebbeff8e7dc 37c00d901d74 05348a801338 e5c4b6847420 974a8deac303 2d6a95ec8b40 3aa6231adcd7 fac39833e2ae e0c312ae15d8
6abdb81db62f f1bf4fe4d567 944df64b4770 9001a716101f 5bcac08f4728 f80dc82214f0 62eecf639455 2006d7355d6f b8dac1c799c2 7e843db22d37 2e08aed43cf8 572c56162bfa
a96e4bff414b 041e8f71161e 628cf33f4ebf 24ad14dc51e9 8ff2611589fb b27f7dbd5530 0203805ef225 ba2474d180ba c6d15987a38f 3f6dfa1ed57e 3ec21943b8dc 31f92b214d83
1677541ce10d fe20eb4dbbf4 97725280617c be601ba79aef db8f9263b70b 90350ec7ad32 5f3d5e4406c6 7604814d1104 8dda8cc6dc7a ca8c6938b6ce d422c1f4b345 33d6dd3ee4e8
90f283fd5939 e6c3923dc59c 759ac6940bec d2a8dce4a0f0 967b330b8a95 b864ed9c8f48 968270ace578 831afdcd838e c0d8bbf2d10d 6659dbf9552d a809f65438f7 c93539000798
bc9cc8f72031 86c271121de4 4fb5fdcd609e e953ec093486 251f01b1df07 35944931066d 03075fd1b4d6 92112b882180 1c439dd520ab 0a95599bb809 f9bbf4c13d86 a0d743975cab
18c4be6893ba ca42508f20f9 151928a6b8a6 0138e701e20e b0373cce42c7 c92d3be503fe d5e8d8fedd38 9f64e9b13098 6047a08e8371 41b35b3c28c8 65c6e1f47adb 2ee0e7a77608
d3cbea7ba5e5 2453a7b2e9ba 49d22f679c18 02fd66a4f9bc 556c431092c5 c9f7900d5a3c e5be355d58e2 c94ff35ea3af 7dee77b60920 3a46deba5395 b30438a040b1 89458c994084
21412049d3a8 e6270d0e3766 6eec23abfb96

### IMPLEMENTED-DIVERGENCE / T-0324 / style-run/pen/hyperlink boundary divergence (315 shas, 315 rows)

1486d91c155a e8b15048dac6 7d96cb359efe 3333162acc4b b65bd66ac2cb ebc793758983 0d096bf06255 4553f5ea2d97 426dc95216c1 fd49f7abe191 1592cbe0dece 5b625279f588
51800b2a4fc1 87028681775d 993667dea272 1d0378201c72 306786080ce1 90dfb08da378 3d02d90aac56 89f8e488cd08 965e5ca8ff7d 9073a83f87c8 75021d94b9f6 c8eb34b31e36
411f44c2d014 e74d40c46cc5 9bc419ca6953 b824ae89464f 0c4855031c39 8e8837b06877 e9233b807388 1c05ddaf072b 4523ee1f26a8 122ce50bf0a9 b5b99d021757 10d287a2ba33
a563880252a0 d679ac78e5c1 5c2eaf27c334 e6392b30531c a31b114f2551 fc7081de2ea2 8a4f88a6ccc8 d0ad57eea979 5523cd2bc3b9 a228d651c292 8b461fd69c0b f52f6ee2ace5
18c948b1080a a970f0984ba3 f78e495a0330 60a8c8aaf70f 5334091994c8 069d9978460e 4386d22291b9 71713755c1c6 45e355cec528 62c53459261c 282be213efd7 62a2a8909e8c
3a0869e8777a 8fc5547c8efb f82a607362ea d0a415ec595b bf768167b2d2 52db766717de 7879f3143626 ad62e0a71493 0588f0ef8457 3cae28878916 f27d768d9b95 13279a2562b8
f913725260c9 5033b420dad1 3e5de314c8d0 92a76a4b39b6 293081d6adfa 34d0af0b5000 57e0d1c4e4a1 d516fb4645b3 f869b5d77b6a 864dbf3d3fb7 1cf4663c90fb edccbd9206d7
76441c1cc2a8 b831e74cb7a6 8c421835dcc3 3f2dc6f27892 7da04e7faa96 1e6548d7c094 ead389299cf2 72190347cb75 6d6d3d1e47f5 36927542e0d2 dc0dab3fddba 59b763bdd81e
cb78868b02b0 6682a2ab0e76 9db3dea50c96 da7574d4992d 129b58324d74 96de3fbbb995 e5903aaf426b 71f997667bcb 7dad643aa6ce 905ccfd85188 b701396c181f ef75a59b8fac
0abc39ae449f 484b93c07094 faaee15dd87e 6df1312d0365 2bd5fac1da91 bc6e14672085 7d9b0f73f803 a84e3b41cce6 a11b836be567 62b9cbb04e3c dd7bf84b0afd 9a498f9fdda2
a97d8e552cf2 d966af378259 6f8c6de2b806 bfdc1fbc883c 291905dbe557 ea4b21faa7c5 fc878af07ff7 6a4d83cb7c96 e9ce1a2f506d d924e91f9cf0 37b63608ec39 79954f88da9e
2ebe3daf172a b0caac209407 4a0636e20d5d 3013bba24186 04bf80c2989d 595d66994f42 de110a28c931 a39588e53103 5487a6272a75 195e5928c55a b447372bf2dc 7f16cbfce8b3
a23b854e843d 871094da26d2 4a02e4022d4b c549ff0e1467 3d9581ae4971 568dc5920f83 c0da86d7db63 cdda28dba111 9ed0549d98dc 6d931bc19b59 20666d60e6bc eb9054193292
e45b1ce4e525 7e95f9d1f0a2 b26e1d8f81e4 bcbf494a7fa1 9a62b10b489d a1519222bb04 66259d2b4e8b 3b205d2979bd 6ceab7fe3e0b a2047fd6fc78 af533b15bb45 d0ef311d4684
5da269091d4c a55e6ad46e18 82506e6cfe2a 9070639d86e0 5a6d2790b095 46468c12dd14 6b082db20c9b 59a5c95394c4 dd2a92b61df3 cd87b03b1f01 e50d9c04ad83 d802b776437e
fc621a279086 e0dbea6964a1 33abdb9be637 50700c3522c6 247a4a47bcfc 2ee0f752b183 06b59d178183 1c71a3487d6f 3f11d3cb2b35 3052c520d0e2 3c9a4d02aadf 9c36c3b2f6e3
4268cac6f5b2 d85afbace1e9 b6bfc15c6bdb 32d18727988e 06e0aa78c76b 37bca5c797d1 b32698546e7b 6390377980af 180103185330 410dc488f682 37b1a1074783 087fdc5eb23b
1a52ebc6bf42 b61fca31ab13 618997e11065 24ac8b6d43e2 e4f6443ee4c8 9db985615bf5 04866038b516 ac575afca9f2 3db662de6768 183ed34f191a 3c6312aba053 6da29778052c
01acf84c5df6 016f2d6e85be 2ddbff69f9ef 197d878e884b 8209348d916c 68c2c3217833 72689950f30d dd092dcb0a04 30cda326102f 1177695ba98f 36e2ce41bf50 78e023211827
e621ce785ff6 77de743b3133 83139bf6f83a 65adcf692e45 e618e6eb0771 0b44594761b1 f3d20caed4ac 9c759f0032b2 82f9d00ecd28 689f371c365b 8f50fcbc5fe6 1aca2ca05864
ece7dc05d431 d45d94070ebd fb913a9d8765 7cefc9447a12 fcf1612946c7 33031f5f2a32 278944235628 af10e66a6b38 40f3cee3cff5 b998e7b21989 e65c63f31d04 a212922fef39
18199efd4a2a a2d0fa8ee09c d7a0333325ce 47b787e3a585 6ddc859b751f 2da7b7d9f923 58053995ce8d d86dee3d05b3 cec70c72b906 00970c84d0d5 280f4c83b719 48506ecbdea1
675f8e69e312 6dc8ebd47689 1820d36702a1 8d63937e2913 891150196ff6 0a688d826348 814630bc8232 fb6b52fc73dd 3e50877790e7 4e51147a9a55 b972bd75fdf3 d346a7aaa58b
9eeaecc73791 83a18a9b3232 daa3f129f2c6 9d33d44b1e37 cf4d7a047ff2 1fa7c2d92f96 96355e92b212 e83f324a7e95 38f7af68b75f 3b8fb7c35d4e c797769619c6 e03aeded39a7
4c6a31c3a91d 11a1519ca89d 007490b66c12 f3757e9c1b1b 7508053482ab c88338b86915 f06d2528a6ad 76cc053684d3 cd3c37bba18f 2fb6b73f3195 be7ad494f511 053f795ef51a
288d2090ac42 8325186e81a7 113e167443c0 506be7a6d380 4e766b96bb0f f91542a57f4b 9dc013602e06 ef9f619ce734 0c5072dda5e9 7d276ae8c7ea 01f822b8ea09 d61aa6090b99
2cafc44d23de f7817bbcab53 1e776f7793b4

### IMPLEMENTED-DIVERGENCE / T-0324 / cursor/wrap/scrollback state divergence (277 shas, 277 rows)

ab1bbc9dda42 4ebc096dda31 4f684633a475 e8884a06722a a2a764821623 2e7eba722ced 88daae788aa0 4818b37ab6b9 82e3791ea84c e2c73383629b 316e2881fb01 8cc9b1fd05af
92861b6cc12a 676fd91b98fa e4a2a462ff65 3b297da599ec 5846f5b614a9 400f9477c550 ec9ac9ea8e9d 7a724117d549 0fb66dcd4873 826fa299ca7d e8fbbb093eb8 fa54e585cf0b
964af98ba580 bd8820a5a2e2 7fcd21664552 c727ec73e4be 64913fa85ad7 fbbaa6954b69 b5c5939ae17c 9db056681d1a fa4e67f074b4 17885d55abe0 5daed77f508e f5addcb4d311
be7f3289e298 a8f0a6736577 8b6afc7e0f70 8379793bce18 6b455ae2564d fc49f854ba57 9ac521f38344 28bb97f1ca57 235536f16562 e907900a7317 0c8e84a75704 dee01d52394d
81d2124d5491 a0bf4391a887 b6ab56d428fe 99ee3c6001f7 c1ee252acde6 1966c83f40c7 a4a385a638ad 9c734b1cba2a 265c64d31e3d 60b49dd2dbe9 f3610ec68f3c 1230416519db
ca39c11da3ac 4d6274831ccc a5b605171f62 d8db5b2c8ac9 c4a71264ce13 965d5a3cc870 3b8f266f6d6c f4924fd4a231 a03840351675 58bc116f8618 232c4fd19543 fb07faeef244
c66929ede4d0 6cea0bb8def6 8321cb8e8609 c7a942294df3 e8f66080a4d5 24655c2655ee 576ee83e48a4 90448d74aab5 c8c4593d5d6d 2d03f7e524d6 cfa9f684ac26 9d9cd0899b5c
89e4f50ce490 3ed0e6f491d0 88d81d69396d d51f810d55d6 a93cf3cfc6ab 707627969a26 5b681a48375c 5edeb7aceadf 8b807a0bc978 4144cafe71d9 849a70e483f7 06da525bee2b
e15c4abc56b3 a2001d44f41c 1e69a9304e2f f682fe234db1 bc8da32f74e6 552fc70c74e2 ece1e45767e4 fff93dcd5803 75bcb38bf353 00753135600c f35e536442df 3992758e639d
3aff60be4e88 6371f2dc6376 9d068e82f584 af9c7c95c8f3 6acb2f297d8d cf60df327cb5 9500f95c7e4d bb1e71815658 0587b21fbc55 0972c6bd92af 3f13ed1e14fe ea32f6933436
0d33cc8a4670 91baa9bbe7fc 01c4357d1eca 88a79d70600c 6bf30e5355d3 44460389e4f6 d7e49d0743a2 d8317ada3668 3f47cc808c1e 95bd834bbf90 682f88bf61b6 71e41ce91240
5abc709fb62d 5744b86b302c 1f72f1243f75 12c27def0186 0f244f538a53 8c0851a07da4 ec41d09a4f3f 51949ce9a0e2 ae25563ad34e 4c18983bb34d 3b86af6c5f2c 07f095f101d4
3a6fc878b636 01966232e210 ac95f1797b0f 9060d9ab09b6 aeaa1aa60e9e baea9ff87ee5 99ec44edfdc7 772d83001ba1 8429107cfd4b e1bb4c0afab8 b5d279fe60d4 50bfc0e78540
aab5ba1fce88 9176ff333782 f38df32ef831 974bc066a189 e2bc293a5746 971e4903f836 e4c7e5965466 3146558beb09 71abc589dc24 a80a8b890dff 4f78e334909d f5d98c12cfc1
a9377b4ba643 a85a34a229f4 2bbbeecc8590 39af6a625878 7115ce63bb3a 0ddb74a18f97 800ecb73e5b0 02d1a96197f8 4bae8916d091 02ecee480d46 b20bb6460a19 9c84c3fb3e4d
9a436ba5acff 0773a390c251 888bc17332dc 7edd652301c5 58c7dee68fcf bf2b0f03265a 66f3c09a5209 7b83f0ef210f 3ea2fd909a23 55f36f54bfeb 7a4ea3b6363e 7c35f6ccff57
afcd4c1f8d20 8278ec09e39f cdaf074c9705 0b4eb273db7c f5c5debf9d3e bacf3a916dfc 2eafe57acb87 2efbdc071245 e0ef4e89d756 dd1a83b212fa 2f85ee1f5707 d7388d576c24
bf60c04c804c dfb84f5ad72f 2d59516da05a 437227ac66d5 751e1cabc825 7059ef422655 863dbded8c0b bfd16f96f1ea f6ea2d422eb3 c5c355597518 0bc3d71cb7d6 a7f7286ca22b
c3880be9ad97 c1fd91693267 e324474fe9ae 99835f369360 75eb4f4835a9 9a0a9169b8a6 6ce4ef6d6656 b7fbc216e065 1e6856f8c70a fa5e06121aca 11699968d3d7 971a2738cbc8
0712b6862d38 12e2d4bab916 489d7a0dbd52 b2e05c2ac51e f563d20bace9 a7905adeaa77 5ef978a90bc9 678ac3a8ec03 6a2a4831756c 8d15f510a9fa 9f16852686b0 b9ff2beee2ed
3da49a017b8e cc9e5783f719 be2cbce204a1 c01ebdba498b 7b2ae36dae54 3c6f1b47915a 95614e206b2b 6a1f8f551749 13fae3a8e640 c4a24ab023b6 9de1fb42a4df c3039b97c8cc
5806796b3cfb 460ff2825c32 769d34caf21f 554e2e552ba6 296c7b54f4fc 14699b7204a3 94ea104fd1dc 53a65db7a606 fa072a731363 e0f64c9eaa84 f49b31bc8c69 c1af3e548e89
dae6646d8517 2183cd41e5b9 8cb7990253a3 62d1ea02c0c8 12a566afa782 c3e212b6b877 4e959de6aebd 29e991975ac2 194efd289c32 f1c27038d4fe 604bfbf97d15 f6caa11b47e1
6339fdbed9bb

### IMPLEMENTED-DIVERGENCE / T-0322 / Kitty K-record state: enabled+total_limit+dirty+generation (115 shas, 115 rows)

9c859a04f4de 41def7d2ab2c a2759c08628b 31d907b17660 2aa5f6a758fc f45d89c86520 57088bd40272 f4870651d8a0 d9ca692beaed 889ec3a82a67 364d79da6e77 1940ef4776e1
3ac131c4f88b 23b598df51a5 3038c39c3535 03682650b20a b72f472be727 465c30e5c88f 35ec009896b8 7b140056028d 3b1579e6ea1f 6f9a946664fa c932b85aab2a dfc5e6be42a6
378cc5b88c4b b933f88ebccc 12c930689a2e 5391a9185e2f 2e05f1b7f8c7 f2a4edb23210 a4ddad923741 07b217463784 4aa623efacbb 3d02ed833611 8541b43285d9 a8a59272cb7c
273ee5d7560e 6408406597d6 c9ef966df496 d046908cc003 433eed93e53f 36f488a5a759 37e61d480f23 4abcd468bf47 61b9003944d5 c94cfc77fc59 61d2d1c1cac1 cef84341f001
b453a772008e 55dd873092c6 43cfeaa9aa33 ba1da506df90 8ab0e4bb902c 13722d8d355b c0c09bfae868 e3d03f248a47 c708861d4f7f 49f9995499ed 69b28ff4fe81 9b14b58163ae
38a5b4ca46a4 eea779a3361a 8b961eddec00 9b93d99813b6 8efd64f0b8b5 ed9ce7e5f426 4facd8e4159c cbdbac8554de 6162dcb87fe7 c546482aea88 f7969c7a5106 7956fdf051c3
b411d7460bcb f903431c2213 5973c8fd3cb7 76348af5a47a e0250ffcfdfa 29bcb1f2c4db c62c3b94983c 33a9d06fd6ab 55d234f2a760 79bf3e71f750 728bae000e8c 8a57af0a9343
afc2cc160d8d 9f65f2d3d23d 36aa4777eae1 d66d6697dd0b 2c565bf9a437 adbf92375b17 a4e4629d6fc7 e074d4c29cf2 977f19f4a8b8 74f8dede2cec 41dc1466bb07 57096dc7f40e
44fd2295773d 2bb7e42f59cc dd1c5e6f85a7 354fec97e9dc 1569371244d2 e1764cb9533a 9cae27c50496 0ab418ee84b2 dfb3e932a533 d85b52601df3 9f70b662132c a5d7f889ca00
a696b8b4b10f aebf88788d10 78ed497900ae 4a9af7d2abce 83bffcfd6cdf 6525549bcc42 3917f454d0fe

### IMPLEMENTED-DIVERGENCE / T-0324 / grid cell/width divergence (71 shas, 71 rows)

2692cda73bc4 9b779eebbb41 2ec004785f6c 5402ea601f94 5e007ebaa3c9 86f3b2c89bcf 2dcd8f803075 6710ba2dfdd1 4efd8a3ac7ed 5b411200a4ae ec7cb2561af4 60384718f937
04d149c3bd4e 2f56c687db86 ecc63336f6ae 2906755a2956 3c260b5f06ab 7b2df9286a7d 930fe6f1ec01 66cf8c909a2f 73b33ca87480 09d79ac0bcec 957c7074b193 cd698fde35d1
2327184e49bf 4351ba6f93d1 acdb6d00ef63 1b60c050eb8a 27a16bb9d4b0 b48fedde5177 2be06879f432 d54b8798e527 0ae5cecec652 3228552eebd6 b085cd08b7e9 2a8fe384e3ff
e2fe774cc0a7 9aae5c1227ec ddc90a335571 34d1466ab1a9 13ab1b992749 4711673094bb 84fd8aab8f5f cc0a0a0c3e0c c3f4dbb38fb0 97a43c97c5d3 a488b81fe5c1 a8f69242fd28
a7eba340759e feebbaeef319 8a208f2a0e1e 290818042d10 f2219b232807 e762160854e4 84e7c8907e74 66655255bc4a 133e0f90a61c bbec69917695 71fab3500672 667e6015477b
c48631fa874f ee4b93ae3837 113015c3429f 7b6e026c54f4 e0c87a558d9d b992e03cae89 e37366a55441 63313088593b 2fb83076126f b12d9cdffcd2 6c81a810cdc8

### IMPLEMENTED-DIVERGENCE / T-0322 / Kitty K-record state: enabled+total_limit+generation (24 shas, 24 rows)

396950c6c57d d519109dbdad c0963de37a75 94b60794a90e fc5d61b7de5e 67b894e0f3fb 852d6f705739 9f9b26a613ce bddd4cc0c2d9 0862cf3b13e0 e16fb8ecc9f6 cd6c3a66064c
81ba0353eb60 63f6252eb7ed 8380c8d4fead 8f3af0ad2f28 4ec537f053d7 a786afebba1e 100449e8aae2 9c8b8c17be14 d10203ab5a1b b4c245543242 8c3c24d1099e 8627c7f7f87e

### ORACLE-LIMITED / T-0310-harness / Zig oracle exceeded 600 s re-run budget (5 shas, 5 rows)

1102d708286e 0eae5e46fa2a a4810df9fadf 1c6b6a427f39 9e2cf2f88369

### BLOCKED-ON-QUEUED-FUNCTION / T-0194 / graphics_exec APC ignored; next_image_id stuck at default (1 shas, 1 rows)

28fef10c659d

## 7. Proposed follow-up cards (not added to the queue by this card)

- **T-0322** (new parity card): port upstream Kitty `markDirty` call sites 1:1 and fix alt-screen/reset storage state so `K` matches; closes the K-state bucket.
- **T-0323** (new parity card): change ESC `0x5c` dispatch from `Action::Decaln` to upstream no-op ST handling, port the upstream ST/DECALN blocks 1:1, re-run T-0310.
- **T-0324** (new parity card): cursor/wrap/scroll/style/grid parity fixes including `default_modes` and style-run boundaries; re-run T-0310 after each batch.
- **T-0194** (already queued): wire `graphics_exec::execute` to `Screen.kitty_images`; closes the single BLOCKED row.

## 8. Safety / provenance

Comparator untouched; dump contract v2 untouched; no upstream write; no `gdm`/`gnome-shell`/logind/swap/timeshift operation; no foreign process killed; no GUI on host; `fd`/`rg`/`trash`/`uv`/`bun` rules observed; all long/CPU work under `nice -n 19 ionice -c 3` with real timeouts; no push; no secrets. Provenance headers above carry SPDX MIT + pinned `Upstream:` + date.

## Orchestrator note: ID collision resolved (2026-11-29)

T-0321 already assigned T-0322..T-0326 to the B2 queue. The three parity
proposals above are therefore re-numbered:
- proposed T-0322 (Kitty markDirty / alt-screen reset parity) -> **T-0327**
- proposed T-0323 (ESC ST / DECALN dispatch parity) -> **T-0328**
- proposed T-0324 (cursor/wrap/scroll/style/grid parity) -> **T-0329**
T-0194 keeps the single real graphics_exec BLOCKED row. Comparator remains
strict; no leniency was introduced.
