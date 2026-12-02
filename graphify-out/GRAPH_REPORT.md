# Graph Report - OmniWidget  (2026-12-02)

## Corpus Check
- 169 files · ~124,533 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: .graphify-bak 1, (none) 1, .icns 1)

## Summary
- 2253 nodes · 4984 edges · 96 communities (81 shown, 15 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 128 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `9689152e`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- draft.ts
- capture.rs
- ClipRow.tsx
- pomodoro.rs
- spotify/state.ts
- Engine
- Ring
- llm/mod.rs
- spotify/mod.rs
- watcher.rs
- todo.rs
- nowplaying.ts
- package.json
- pdf.rs
- api.rs
- callback.rs
- staging.rs
- bridge.ts
- SpotifyError
- converter/mod.rs
- ConvError
- pkce.rs
- settings/index.tsx
- images.rs
- bundle
- window_manager.rs
- ShellState
- images.rs
- intake.ts
- privacy.rs
- geometry.rs
- clipboard/mod.rs
- sysmon.rs
- overlay/main.tsx
- converter/index.tsx
- todo/index.tsx
- qr/index.tsx
- pomodoro.ts
- controller.ts
- job.rs
- formats.rs
- pdf_docx.rs
- Format
- with
- Sealer
- qr.rs
- quickadd.ts
- manager
- doc.rs
- Control
- compilerOptions
- converter/api.ts
- WebviewWindow
- nowplaying.ts
- test-tabs.mjs
- sysmon/index.tsx
- nowplaying/win.rs
- indicators.ts
- brightness/win.rs
- audio.rs
- compose.ts
- DrawPad.tsx
- show
- preact
- default.json
- control_req
- autostart.rs
- PcmSource
- omniwidget
- anatomy/index.tsx
- TargetPicker.tsx
- App
- IslandBar.tsx
- Mode
- generate.ts
- Storage
- IdeaPanel
- Scanner
- SegmentField.tsx
- JobEvent
- scripts
- lib.rs
- scheduler.rs
- @tauri-apps/plugin-dialog
- tabs.ts
- manager
- RowProps
- pdf.rs
- decode_rgba
- DropHandlers
- Config

## God Nodes (most connected - your core abstractions)
1. `ConvError` - 69 edges
2. `SpotifyError` - 54 edges
3. `Storage` - 53 edges
4. `ClipState` - 43 edges
5. `preact` - 41 edges
6. `ShellState` - 32 edges
7. `Ring` - 28 edges
8. `Format` - 27 edges
9. `lock()` - 25 edges
10. `convert()` - 25 edges

## Surprising Connections (you probably didn't know these)
- `mutate()` --calls--> `now_ms()`  [INFERRED]
  src-tauri/src/plugins/pomodoro.rs → src-tauri/src/plugins/clipboard/mod.rs
- `snapshot()` --calls--> `now_ms()`  [INFERRED]
  src-tauri/src/plugins/pomodoro.rs → src-tauri/src/plugins/clipboard/mod.rs
- `daftar_bernomor_docx_dari_numbering()` --calls--> `item()`  [INFERRED]
  src-tauri/src/plugins/converter/doc.rs → src-tauri/src/plugins/clipboard/store.rs
- `run()` --indirect_call--> `classify()`  [INFERRED]
  src/modules/qr/index.tsx → src/modules/qr/payload.ts
- `onClearBlocks()` --calls--> `emptyFields()`  [EXTRACTED]
  src/modules/anatomy/index.tsx → src/modules/anatomy/segments.ts

## Import Cycles
- 1-file cycle: `src-tauri/src/plugins/clipboard/crypto.rs -> src-tauri/src/plugins/clipboard/crypto.rs`
- 2-file cycle: `src-tauri/src/plugins/clipboard/crypto.rs -> src-tauri/src/plugins/clipboard/mod.rs -> src-tauri/src/plugins/clipboard/crypto.rs`
- 2-file cycle: `src-tauri/src/plugins/clipboard/mod.rs -> src-tauri/src/plugins/clipboard/ring.rs -> src-tauri/src/plugins/clipboard/mod.rs`
- 2-file cycle: `src-tauri/src/plugins/converter/job.rs -> src-tauri/src/plugins/converter/mod.rs -> src-tauri/src/plugins/converter/job.rs`
- 2-file cycle: `src-tauri/src/plugins/spotify/error.rs -> src-tauri/src/plugins/spotify/mod.rs -> src-tauri/src/plugins/spotify/error.rs`
- 2-file cycle: `src-tauri/src/plugins/converter/mod.rs -> src-tauri/src/plugins/converter/output.rs -> src-tauri/src/plugins/converter/mod.rs`
- 2-file cycle: `src-tauri/src/plugins/converter/formats.rs -> src-tauri/src/plugins/converter/mod.rs -> src-tauri/src/plugins/converter/formats.rs`

## Communities (96 total, 15 thin omitted)

### Community 0 - "draft.ts"
Cohesion: 0.18
Nodes (23): isOutputFormat(), clean(), Draft, DRAFT_KEY, emptyDraft(), parseDraft(), serializeDraft(), DEFAULT_LANG (+15 more)

### Community 1 - "capture.rs"
Cohesion: 0.10
Nodes (22): capture_annotate(), capture_close(), capture_patch(), capture_pick(), capture_qr(), capture_recent(), capture_start(), CaptureState (+14 more)

### Community 2 - "ClipRow.tsx"
Cohesion: 0.05
Nodes (43): clipApi, onClipChanged(), ClipRow(), Props, base, IconExpand(), IconGear(), IconImage() (+35 more)

### Community 3 - "pomodoro.rs"
Cohesion: 0.11
Nodes (36): cfg(), commit(), Config, EVENT, log_session(), migrasi_menambah_kolom_dan_idempoten(), migrate(), mutate() (+28 more)

### Community 4 - "spotify/state.ts"
Cohesion: 0.06
Nodes (47): copyText(), spotifyApi, ConnectPanel(), copy(), Props, Controls(), Props, REPEAT_LABEL (+39 more)

### Community 5 - "Engine"
Cohesion: 0.33
Nodes (6): Engine, Audio, Doc, LibreOffice, Native, Pdfium

### Community 6 - "Ring"
Cohesion: 0.10
Nodes (24): anggaran_disk_menggusur_gambar_tertua_tapi_tidak_yang_terbaru_atau_tersemat(), anggaran_thumbnail_ram_melepas_yang_tertua_dulu(), batas_sematan_dan_pelepasan_menggusur(), CAPACITY, duplikat_pindah_ke_depan_dan_tetap_tersemat(), Fnv, fnv_vektor_standar_dan_domain_terpisah(), hash_image() (+16 more)

### Community 7 - "llm/mod.rs"
Cohesion: 0.10
Nodes (37): ANTHROPIC_VERSION, api_error(), base_url_https_wajib_kecuali_localhost(), blocking(), build_request(), cfg(), CONFIG_KEY, config_round_trip_dan_secret_tidak_bocor_ke_status() (+29 more)

### Community 8 - "spotify/mod.rs"
Cohesion: 0.12
Nodes (28): Access, bearer(), cover_url_ok(), EXPIRY_SKEW, forget_session(), HTTP_TIMEOUT, image_mime(), KEY_CLIENT_ID (+20 more)

### Community 9 - "watcher.rs"
Cohesion: 0.15
Nodes (6): capture(), Handler, read_png(), retry_delay(), source_app(), spawn()

### Community 10 - "todo.rs"
Cohesion: 0.15
Nodes (28): apply_chip(), changed(), chip_label(), clean_memvalidasi_input(), COLS, EVENT, get(), input() (+20 more)

### Community 11 - "nowplaying.ts"
Cohesion: 0.11
Nodes (27): actionError(), emit(), friendlyError(), ls, MusicState, persistHistory(), poll(), refreshNow() (+19 more)

### Community 12 - "package.json"
Cohesion: 0.12
Nodes (21): devDependencies, autoprefixer@^10.4.20, postcss@^8.4.49, @preact/preset-vite@^2.8.2, tailwindcss@^3.4.17, @tauri-apps/api@^2.0.0, @tauri-apps/cli@^2.0.0, typescript@^5.3.3 (+13 more)

### Community 13 - "pdf.rs"
Cohesion: 0.16
Nodes (20): A4, batas_tepat_di_ambang_min_dpi(), BudgetError, InvalidSize, TooLarge, halaman_normal_memakai_dpi_target(), halaman_raksasa_ditolak(), halaman_sangat_kecil_tetap_minimal_1_piksel() (+12 more)

### Community 14 - "api.rs"
Cohesion: 0.12
Nodes (26): API_BASE, api_error(), Device, error_token_invalid_grant_berarti_login_ulang(), exchange_code(), MAX_BODY_BYTES, parse_device(), parse_devices() (+18 more)

### Community 15 - "callback.rs"
Cohesion: 0.11
Nodes (20): decide(), Hit, hit(), keputusan_menerima_hanya_state_yang_cocok(), page!, MAX_HEAD_BYTES, PAGE_BAD, PAGE_DENIED (+12 more)

### Community 16 - "staging.rs"
Cohesion: 0.14
Nodes (24): check_size(), converter_stage_upload(), COUNTER, default_out_dir(), discard(), ekstensi_palsu_tidak_lolos_tapi_isi_valid_tanpa_ekstensi_lolos(), MAX_AGE, MAX_EXT_CHARS (+16 more)

### Community 17 - "bridge.ts"
Cohesion: 0.09
Nodes (19): preact, EVENTS, bridge, ModuleDef, MODULES, BrightnessModule(), apply(), PRESETS (+11 more)

### Community 18 - "SpotifyError"
Cohesion: 0.08
Nodes (19): SpotifyError, Api, BadClientId, Browser, Cancelled, Denied, Forbidden, Invalid (+11 more)

### Community 19 - "converter/mod.rs"
Cohesion: 0.20
Nodes (17): detect(), converter_cancel(), converter_open(), converter_probe(), converter_start(), execute(), is_output_file(), JobOptions (+9 more)

### Community 20 - "ConvError"
Cohesion: 0.07
Nodes (21): ConvError, Audio, BadOutDir, BadPageSize, Cancelled, Doc, EmptyUpload, Image (+13 more)

### Community 21 - "pkce.rs"
Cohesion: 0.13
Nodes (14): AUTHORIZE_URL, authorize_url(), CALLBACK_PATH, challenge_of(), challenge_sesuai_vektor_rfc_7636_lampiran_b(), Pkce, random_b64(), REDIRECT_PORT (+6 more)

### Community 22 - "settings/index.tsx"
Cohesion: 0.14
Nodes (9): SettingsModule(), pickTheme(), ./glass-dark.css?url, ./neo-brutalism.css?url, ./retro.css?url, applyTheme(), loadSavedTheme(), ThemeDef (+1 more)

### Community 23 - "images.rs"
Cohesion: 0.12
Nodes (14): create(), decode(), entry(), kunci_tetap_sama_menghasilkan_sealer_yang_saling_kompatibel(), menolak_kunci_salah_aad_salah_dan_data_diubah(), NONCE_LEN, OsKeyStore, random_key() (+6 more)

### Community 24 - "bundle"
Cohesion: 0.07
Nodes (28): app, macOSPrivateApi, security, windows, build, beforeBuildCommand, beforeDevCommand, devUrl (+20 more)

### Community 25 - "window_manager.rs"
Cohesion: 0.11
Nodes (16): ANIM_GEN, err(), EXPANDED_DIP, FRAME_MS, monitor_area(), MOVE_GEN, PILL_H_DIP, PILL_W_DIP (+8 more)

### Community 26 - "ShellState"
Cohesion: 0.07
Nodes (24): build_main(), eligible(), enter_deep_sleep(), is_asleep(), MAIN, RECHECK, shell_activity(), shell_deep_sleep() (+16 more)

### Community 27 - "images.rs"
Cohesion: 0.08
Nodes (41): aad(), Analysis, analyze(), analyze_memberi_ukuran_asli_dan_thumbnail_dalam_batas(), delete(), exists(), gambar_derau_turun_ke_sisi_lebih_kecil_agar_muat(), gambar_kecil_tidak_diperbesar_dan_png_rusak_ditolak() (+33 more)

### Community 28 - "intake.ts"
Cohesion: 0.12
Nodes (26): islandHold, subs, withHold(), useFileDrop(), Candidate, extFromMime(), extOf(), filesFromClipboard() (+18 more)

### Community 29 - "privacy.rs"
Cohesion: 0.18
Nodes (16): blocks_recording(), can_include_in_history_dword_dan_gagal_tertutup(), DENY_APPS, denylist_aplikasi(), fmts(), format_sensitif_tak_peka_huruf_besar_kecil(), has_sensitive_format(), history_blocked_by_dword() (+8 more)

### Community 30 - "geometry.rs"
Cohesion: 0.15
Nodes (26): anchored_resize_clamps_at_edges(), anchored_resize_keeps_center(), anchored_x(), Area, clamp_into(), ease_out_cubic(), easing_endpoints(), free_position_is_clamped_inside_area() (+18 more)

### Community 31 - "clipboard/mod.rs"
Cohesion: 0.07
Nodes (51): KeyStore, boot(), clipboard_clear(), clipboard_paste(), clipboard_pin(), clipboard_remove(), clipboard_set_settings(), clipboard_snapshot() (+43 more)

### Community 32 - "sysmon.rs"
Cohesion: 0.15
Nodes (20): daftar_proteksi(), ensure(), GUARD_TICK, is_descendant(), is_protected(), MEM_PRESSURE, ProcGroup, PROTECTED (+12 more)

### Community 33 - "overlay/main.tsx"
Cohesion: 0.11
Nodes (25): ColorFormat, formatColor(), FORMATS, hue(), inkOn(), Rgb, toHex(), toHsl() (+17 more)

### Community 34 - "converter/index.tsx"
Cohesion: 0.22
Nodes (8): DropZone(), FileIcon(), Props, UploadIcon(), Props, shortenMiddle(), splitPath(), Notice

### Community 35 - "todo/index.tsx"
Cohesion: 0.16
Nodes (15): anchors(), api, clearRing(), Editor(), group(), Input, setAnchor(), Task (+7 more)

### Community 36 - "qr/index.tsx"
Cohesion: 0.18
Nodes (12): Maker(), QrModule(), Tab, buildPayload(), classify(), contrast(), Fields, Scanned (+4 more)

### Community 37 - "pomodoro.ts"
Cohesion: 0.18
Nodes (19): act(), fmt(), ICON, Phase, PHASE_LABEL, pomo, PomoConfig, PomoSnap (+11 more)

### Community 38 - "controller.ts"
Cohesion: 0.18
Nodes (20): converterApi, JobStatus(), label(), OutputFolder(), actions, dispatch(), subs, syncIndicator() (+12 more)

### Community 39 - "job.rs"
Cohesion: 0.24
Nodes (6): antrean_membatasi_konkurensi(), DEFAULT_CONCURRENCY, id_unik_dan_cancel_menyalakan_token(), JobHandle, JobRegistry, pembatalan_membangunkan_job_yang_antre()

### Community 40 - "formats.rs"
Cohesion: 0.26
Nodes (13): AUDIO_SOURCES, AUDIO_TARGETS, dokumen_bisa_menjadi_pdf(), dokumen_memiliki_rute_dua_arah(), find(), IMAGES, m4a_hanya_sumber_bukan_target(), pdf_bisa_menjadi_docx() (+5 more)

### Community 41 - "pdf_docx.rs"
Cohesion: 0.05
Nodes (55): Align, Center, Justify, Left, Right, baris_bersambung_menjadi_satu_paragraf_dan_berhenti_di_baris_pendek(), build_lines(), build_paragraphs() (+47 more)

### Community 42 - "Format"
Cohesion: 0.11
Nodes (18): Format, Bmp, Docx, Flac, Gif, Html, Ico, Jpg (+10 more)

### Community 43 - "with"
Cohesion: 0.11
Nodes (17): runs-on, steps, jobs, build, name, on, push, workflow_dispatch (+9 more)

### Community 44 - "Sealer"
Cohesion: 0.31
Nodes (9): AAD, bolak_balik_menjaga_urutan_sematan_dan_id_u64_besar(), count(), isi_di_disk_terenkripsi_dan_kunci_salah_tidak_membuka(), item(), load_all(), save_all(), simpan_ulang_mengganti_isi_dan_tidak_menumpuk() (+1 more)

### Community 45 - "qr.rs"
Cohesion: 0.12
Nodes (17): build(), decode_gray(), ec(), err(), generate_lalu_scan_bolak_balik(), hex(), MAX_FILE_BYTES, MAX_SIDE (+9 more)

### Community 46 - "quickadd.ts"
Cohesion: 0.20
Nodes (9): DAYS, nextFuture(), nextOccurrence(), Parsed, parseQuickAdd(), Repeat, REPEAT_LABEL, REPEATS (+1 more)

### Community 48 - "doc.rs"
Cohesion: 0.07
Nodes (60): attr_value(), baris_teks_polos_dipertahankan_di_docx_dan_pdf(), batas_waktu_libreoffice_bertambah_dengan_ukuran(), Block, Code, Heading, List, Paragraph (+52 more)

### Community 49 - "Control"
Cohesion: 0.13
Nodes (14): Control, Next, Pause, Play, Previous, Repeat, Seek, Shuffle (+6 more)

### Community 50 - "compilerOptions"
Cohesion: 0.13
Nodes (14): compilerOptions, jsx, jsxImportSource, module, moduleResolution, noEmit, paths, skipLibCheck (+6 more)

### Community 51 - "converter/api.ts"
Cohesion: 0.21
Nodes (14): loadPrefs(), savePrefs(), DEFAULT_PREFS, OutputPrefs, parsePrefs(), PREFS_KEY, Engine, Format (+6 more)

### Community 52 - "WebviewWindow"
Cohesion: 0.42
Nodes (9): active_area(), animate_to(), on_display_changed(), on_moved(), place(), settle_after_drag(), snap_to_top_center(), window_cursor_inside() (+1 more)

### Community 53 - "nowplaying.ts"
Cohesion: 0.18
Nodes (29): music, useMusicTick(), useNowPlaying(), useVolumeOnce(), ExternalIcon(), ListIcon(), MuteIcon(), NextIcon() (+21 more)

### Community 55 - "sysmon/index.tsx"
Cohesion: 0.26
Nodes (8): Card(), gb(), Group, mb(), Sample, SysmonModule(), trimSelf(), TopApps()

### Community 56 - "nowplaying/win.rs"
Cohesion: 0.05
Nodes (38): nowplaying_control(), nowplaying_open_uri(), nowplaying_set_volume(), nowplaying_state(), nowplaying_volume(), setup(), Snapshot, unsupported() (+30 more)

### Community 57 - "indicators.ts"
Cohesion: 0.13
Nodes (9): startActivityReporter(), FromRust, Indicator, indicators, items, Msg, startIndicatorBridge(), subs (+1 more)

### Community 58 - "brightness/win.rs"
Cohesion: 0.06
Nodes (10): Com, com(), err(), first(), get(), query(), services(), set() (+2 more)

### Community 59 - "audio.rs"
Cohesion: 0.11
Nodes (26): anggaran_memori_memperhitungkan_kanal(), CANCEL_STEP, check(), convert(), decode(), encode_berhenti_saat_dibatalkan(), encode_flac(), encode_mp3() (+18 more)

### Community 60 - "compose.ts"
Cohesion: 0.24
Nodes (10): Props, compose(), composeSegment(), DEFAULT_FORMAT, filledCount(), FORMATS, neutralizeClosing(), normalize() (+2 more)

### Community 61 - "DrawPad.tsx"
Cohesion: 0.15
Nodes (30): arrowHead(), boxOf(), clampSize(), fontSize(), isDark(), MAX_SIZE, MIN_SIZE, moved() (+22 more)

### Community 62 - "show"
Cohesion: 0.31
Nodes (8): wake(), init(), Placement, RestoreFree, TopCenter, show(), toggle(), toggle_show()

### Community 63 - "preact"
Cohesion: 0.15
Nodes (17): errText(), llm, LlmConfigInput, LlmProvider, LlmStatus, Props, Sandbox(), execute() (+9 more)

### Community 64 - "default.json"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

### Community 65 - "control_req"
Cohesion: 0.17
Nodes (12): control_req(), devices_req(), player_req(), Reply, Req, request_kontrol(), send(), valid_device_id() (+4 more)

### Community 72 - "anatomy/index.tsx"
Cohesion: 0.13
Nodes (15): FormatToggle(), SegmentField(), Toast(), ToastState, ToastTone, useToast(), estimateTokens(), isBlank() (+7 more)

### Community 73 - "TargetPicker.tsx"
Cohesion: 0.14
Nodes (10): FormatSelect(), openMenu(), step(), Props, SelectOption, KIND, kindOf(), Props (+2 more)

### Community 75 - "App"
Cohesion: 0.28
Nodes (14): App(), armOpen(), choose(), hover(), isOpen(), mustStay(), onDown(), onEnter() (+6 more)

### Community 76 - "IslandBar.tsx"
Cohesion: 0.21
Nodes (9): useIndicators(), clock(), IslandBar(), badge(), liveOf(), tip(), Props, today() (+1 more)

### Community 77 - "Mode"
Cohesion: 0.28
Nodes (6): Mode, Expanded, Pill, release_programmatic_later(), set_mode(), window_set_mode()

### Community 78 - "generate.ts"
Cohesion: 0.26
Nodes (11): asText(), buildGeneratorRequest(), extractObject(), GenerateInput, KEY_ALIASES, normKey(), parseGenerated(), SYSTEM() (+3 more)

### Community 79 - "Storage"
Cohesion: 0.13
Nodes (14): blocking(), kunci_secret_ditolak_untuk_perintah_webview_tetapi_boleh_untuk_kode_rust(), kv_delete(), kv_get(), kv_set(), MAX_KEY_LEN, MAX_VALUE_BYTES, reject_secret() (+6 more)

### Community 81 - "Scanner"
Cohesion: 0.31
Nodes (8): highlight(), Result(), copy(), say(), Scanner(), fromClipboard(), fromFile(), run()

### Community 82 - "SegmentField.tsx"
Cohesion: 0.29
Nodes (3): Props, MAX_FIELD_CHARS, Segment

### Community 83 - "JobEvent"
Cohesion: 0.29
Nodes (7): JobEvent, Cancelled, Complete, Error, Progress, Queued, Started

### Community 84 - "scripts"
Cohesion: 0.33
Nodes (6): scripts, build, dev, test:web, web:build, web:dev

### Community 85 - "lib.rs"
Cohesion: 0.25
Nodes (5): run(), chip_hanya_disentuh_bila_tugas_itu_yang_berdering(), init(), setup(), urutan_daftar_dan_tenggat_pengingat()

### Community 86 - "scheduler.rs"
Cohesion: 0.20
Nodes (9): backoff_saat_tenggat_tidak_maju(), MAX_PARK, now_ms(), poke(), Scheduler, spin_backoff(), start(), Timed (+1 more)

### Community 87 - "@tauri-apps/plugin-dialog"
Cohesion: 0.50
Nodes (4): dependencies, preact@^10.19.3, @tauri-apps/plugin-dialog@^2.0.0, @tauri-apps/plugin-dialog

### Community 92 - "pdf.rs"
Cohesion: 0.09
Nodes (13): OutKind, Dir, File, convert(), MAX_EXPORT_PAGES, Pages, All, First (+5 more)

### Community 93 - "decode_rgba"
Cohesion: 0.53
Nodes (4): decode_rgba(), qr_scan_clipboard(), qr_scan_file(), remember()

### Community 95 - "Config"
Cohesion: 0.60
Nodes (5): clampNum(), Config(), commit(), num(), settled()

## Knowledge Gaps
- **110 isolated node(s):** `List`, `InvalidSize`, `TooLarge`, `Api`, `BadClientId` (+105 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 669 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **15 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `preact` connect `bridge.ts` to `draft.ts`, `ClipRow.tsx`, `spotify/state.ts`, `nowplaying.ts`, `package.json`, `settings/index.tsx`, `intake.ts`, `overlay/main.tsx`, `todo/index.tsx`, `qr/index.tsx`, `pomodoro.ts`, `controller.ts`, `converter/api.ts`, `nowplaying.ts`, `sysmon/index.tsx`, `indicators.ts`, `DrawPad.tsx`, `preact`, `anatomy/index.tsx`, `TargetPicker.tsx`, `IslandBar.tsx`, `SegmentField.tsx`, `@tauri-apps/plugin-dialog`?**
  _High betweenness centrality (0.073) - this node is a cross-community bridge._
- **What connects `List`, `InvalidSize`, `TooLarge` to the rest of the system?**
  _110 weakly-connected nodes found - possible missing edges._
- **Should `capture.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09878048780487805 - nodes in this community are weakly interconnected._
- **Why does `ConvError` connect `ConvError` to `pdf_docx.rs`, `doc.rs`, `staging.rs`, `converter/mod.rs`, `audio.rs`, `pdf.rs`?**
  _High betweenness centrality (0.024) - this node is a cross-community bridge._
- **Should `ClipRow.tsx` be split into smaller, more focused modules?**
  _Cohesion score 0.05160628844839371 - nodes in this community are weakly interconnected._
- **Why does `Storage` connect `Storage` to `pomodoro.rs`, `llm/mod.rs`, `spotify/mod.rs`, `todo.rs`, `Sealer`, `lib.rs`, `window_manager.rs`, `ShellState`, `clipboard/mod.rs`?**
  _High betweenness centrality (0.019) - this node is a cross-community bridge._
- **Should `pomodoro.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10633484162895927 - nodes in this community are weakly interconnected._