# Graph Report - OmniWidget  (2026-12-02)

## Corpus Check
- 170 files · ~135,495 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: .graphify-bak 1, (none) 1, .icns 1)

## Summary
- 2250 nodes · 4971 edges · 99 communities (82 shown, 17 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 126 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `355e0221`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- draft.ts
- capture.rs
- ClipRow.tsx
- pomodoro.rs
- spotify/state.ts
- window_manager.rs
- Ring
- llm/mod.rs
- spotify/mod.rs
- privacy.rs
- todo.rs
- boot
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
- crypto.rs
- ShellState
- output.rs
- intake.ts
- preact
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
- pdf.rs
- pdf_docx.rs
- Format
- with
- Sealer
- qr.rs
- lifecycle.rs
- manager
- doc.rs
- Control
- compilerOptions
- converter/api.ts
- run
- nowplaying.ts
- test-tabs.mjs
- sysmon/index.tsx
- nowplaying/win.rs
- indicators.ts
- brightness/win.rs
- audio.rs
- compose.ts
- DrawPad.tsx
- .apply_patch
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
- ClipState
- generate.ts
- Storage
- IdeaPanel
- Scanner
- SegmentField.tsx
- JobEvent
- scripts
- guard_membersihkan_kecuali_disarm
- scheduler.rs
- @tauri-apps/plugin-dialog
- tabs.ts
- WebviewWindow
- privacy.rs
- pdf.rs
- lib.rs
- manager
- RowProps
- decode_rgba
- Props
- err

## God Nodes (most connected - your core abstractions)
1. `ConvError` - 69 edges
2. `SpotifyError` - 54 edges
3. `Storage` - 53 edges
4. `ClipState` - 43 edges
5. `preact` - 41 edges
6. `ShellState` - 31 edges
7. `Ring` - 28 edges
8. `Format` - 27 edges
9. `CancelToken` - 25 edges
10. `convert()` - 25 edges

## Surprising Connections (you probably didn't know these)
- `todo_snooze()` --calls--> `now_ms()`  [INFERRED]
  src-tauri/src/plugins/todo.rs → src-tauri/src/core/scheduler.rs
- `exportAs()` --calls--> `withHold()`  [EXTRACTED]
  src/modules/qr/index.tsx → src/core/hold.ts
- `run()` --indirect_call--> `classify()`  [INFERRED]
  src/modules/qr/index.tsx → src/modules/qr/payload.ts
- `onClearBlocks()` --calls--> `emptyFields()`  [EXTRACTED]
  src/modules/anatomy/index.tsx → src/modules/anatomy/segments.ts
- `window_set_lock_snap()` --references--> `Storage`  [INFERRED]
  src-tauri/src/core/window_manager.rs → src-tauri/src/core/storage.rs

## Import Cycles
- 1-file cycle: `src-tauri/src/plugins/clipboard/crypto.rs -> src-tauri/src/plugins/clipboard/crypto.rs`
- 2-file cycle: `src-tauri/src/core/lifecycle.rs -> src-tauri/src/core/window_manager.rs -> src-tauri/src/core/lifecycle.rs`
- 2-file cycle: `src-tauri/src/plugins/converter/job.rs -> src-tauri/src/plugins/converter/mod.rs -> src-tauri/src/plugins/converter/job.rs`
- 2-file cycle: `src-tauri/src/plugins/clipboard/mod.rs -> src-tauri/src/plugins/clipboard/ring.rs -> src-tauri/src/plugins/clipboard/mod.rs`
- 2-file cycle: `src-tauri/src/plugins/spotify/error.rs -> src-tauri/src/plugins/spotify/mod.rs -> src-tauri/src/plugins/spotify/error.rs`
- 2-file cycle: `src-tauri/src/plugins/converter/mod.rs -> src-tauri/src/plugins/converter/output.rs -> src-tauri/src/plugins/converter/mod.rs`
- 2-file cycle: `src-tauri/src/plugins/clipboard/crypto.rs -> src-tauri/src/plugins/clipboard/mod.rs -> src-tauri/src/plugins/clipboard/crypto.rs`
- 2-file cycle: `src-tauri/src/plugins/converter/formats.rs -> src-tauri/src/plugins/converter/mod.rs -> src-tauri/src/plugins/converter/formats.rs`
- 3-file cycle: `src-tauri/src/core/lifecycle.rs -> src-tauri/src/core/tray.rs -> src-tauri/src/core/window_manager.rs -> src-tauri/src/core/lifecycle.rs`

## Communities (99 total, 17 thin omitted)

### Community 0 - "draft.ts"
Cohesion: 0.18
Nodes (23): isOutputFormat(), clean(), Draft, DRAFT_KEY, emptyDraft(), parseDraft(), serializeDraft(), DEFAULT_LANG (+15 more)

### Community 1 - "capture.rs"
Cohesion: 0.10
Nodes (21): capture_annotate(), capture_close(), capture_patch(), capture_pick(), capture_qr(), capture_recent(), capture_start(), CaptureState (+13 more)

### Community 2 - "ClipRow.tsx"
Cohesion: 0.05
Nodes (43): clipApi, onClipChanged(), ClipRow(), Props, base, IconExpand(), IconGear(), IconImage() (+35 more)

### Community 3 - "pomodoro.rs"
Cohesion: 0.10
Nodes (34): cfg(), commit(), Config, EVENT, log_session(), migrasi_menambah_kolom_dan_idempoten(), migrate(), mutate() (+26 more)

### Community 4 - "spotify/state.ts"
Cohesion: 0.06
Nodes (47): copyText(), spotifyApi, ConnectPanel(), copy(), Props, Controls(), Props, REPEAT_LABEL (+39 more)

### Community 5 - "window_manager.rs"
Cohesion: 0.11
Nodes (16): ANIM_GEN, err(), EXPANDED_DIP, FRAME_MS, monitor_area(), MOVE_GEN, PILL_H_DIP, PILL_W_DIP (+8 more)

### Community 6 - "Ring"
Cohesion: 0.10
Nodes (24): anggaran_disk_menggusur_gambar_tertua_tapi_tidak_yang_terbaru_atau_tersemat(), anggaran_thumbnail_ram_melepas_yang_tertua_dulu(), batas_sematan_dan_pelepasan_menggusur(), CAPACITY, duplikat_pindah_ke_depan_dan_tetap_tersemat(), Fnv, fnv_vektor_standar_dan_domain_terpisah(), hash_image() (+16 more)

### Community 7 - "llm/mod.rs"
Cohesion: 0.10
Nodes (37): ANTHROPIC_VERSION, api_error(), base_url_https_wajib_kecuali_localhost(), blocking(), build_request(), cfg(), CONFIG_KEY, config_round_trip_dan_secret_tidak_bocor_ke_status() (+29 more)

### Community 8 - "spotify/mod.rs"
Cohesion: 0.12
Nodes (28): Access, bearer(), cover_url_ok(), EXPIRY_SKEW, forget_session(), HTTP_TIMEOUT, image_mime(), KEY_CLIENT_ID (+20 more)

### Community 9 - "privacy.rs"
Cohesion: 0.15
Nodes (6): capture(), Handler, read_png(), retry_delay(), source_app(), spawn()

### Community 10 - "todo.rs"
Cohesion: 0.15
Nodes (29): apply_chip(), changed(), chip_hanya_disentuh_bila_tugas_itu_yang_berdering(), chip_label(), clean_memvalidasi_input(), COLS, EVENT, get() (+21 more)

### Community 11 - "boot"
Cohesion: 0.29
Nodes (15): boot(), gambar_thumbnail_dilepas_dimuat_ulang_dan_berkas_ikut_terhapus(), keluar_membersihkan_sesuai_pengaturan(), keychain_gagal_sementara_tidak_menghapus_riwayat_tersimpan(), kontrak_json_cocok_dengan_types_ts(), mode_darurat_gambar_sama_tidak_menimpa_atau_menghapus_berkas_tersimpan(), mode_darurat_lalu_persist_dinyalakan_menggabungkan_riwayat(), now_ms() (+7 more)

### Community 12 - "package.json"
Cohesion: 0.13
Nodes (19): devDependencies, autoprefixer@^10.4.20, postcss@^8.4.49, @preact/preset-vite@^2.8.2, tailwindcss@^3.4.17, @tauri-apps/cli@^2.0.0, typescript@^5.3.3, vite@^5.0.12 (+11 more)

### Community 13 - "pdf.rs"
Cohesion: 0.16
Nodes (19): A4, batas_tepat_di_ambang_min_dpi(), BudgetError, InvalidSize, TooLarge, halaman_normal_memakai_dpi_target(), halaman_raksasa_ditolak(), halaman_sangat_kecil_tetap_minimal_1_piksel() (+11 more)

### Community 14 - "api.rs"
Cohesion: 0.12
Nodes (26): API_BASE, api_error(), Device, error_token_invalid_grant_berarti_login_ulang(), exchange_code(), MAX_BODY_BYTES, parse_device(), parse_devices() (+18 more)

### Community 15 - "callback.rs"
Cohesion: 0.11
Nodes (20): decide(), Hit, hit(), keputusan_menerima_hanya_state_yang_cocok(), page!, MAX_HEAD_BYTES, PAGE_BAD, PAGE_DENIED (+12 more)

### Community 16 - "staging.rs"
Cohesion: 0.12
Nodes (25): setup(), check_size(), converter_stage_upload(), COUNTER, default_out_dir(), discard(), ekstensi_palsu_tidak_lolos_tapi_isi_valid_tanpa_ekstensi_lolos(), MAX_AGE (+17 more)

### Community 17 - "bridge.ts"
Cohesion: 0.19
Nodes (6): @tauri-apps/api@^2.0.0, @tauri-apps/api, EVENTS, bridge, Header(), HeaderProps

### Community 18 - "SpotifyError"
Cohesion: 0.08
Nodes (19): SpotifyError, Api, BadClientId, Browser, Cancelled, Denied, Forbidden, Invalid (+11 more)

### Community 19 - "converter/mod.rs"
Cohesion: 0.21
Nodes (16): detect(), converter_cancel(), converter_open(), converter_probe(), converter_start(), execute(), is_output_file(), JobOptions (+8 more)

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
Cohesion: 0.16
Nodes (23): aad(), Analysis, analyze(), analyze_memberi_ukuran_asli_dan_thumbnail_dalam_batas(), delete(), exists(), gambar_derau_turun_ke_sisi_lebih_kecil_agar_muat(), gambar_kecil_tidak_diperbesar_dan_png_rusak_ditolak() (+15 more)

### Community 24 - "bundle"
Cohesion: 0.07
Nodes (28): app, macOSPrivateApi, security, windows, build, beforeBuildCommand, beforeDevCommand, devUrl (+20 more)

### Community 25 - "crypto.rs"
Cohesion: 0.11
Nodes (11): create(), decode(), entry(), KeyStore, NONCE_LEN, OsKeyStore, SERVICE, TAG_LEN (+3 more)

### Community 26 - "ShellState"
Cohesion: 0.10
Nodes (11): AwakeGuard, DEFAULT_SLEEP_SECS, hold_dihitung_dan_idle_diulang_saat_yang_terakhir_lepas(), KEY_ISLAND, KEY_LOCK_SNAP, KEY_SLEEP_SECS, pengaturan_shell_bertahan_setelah_restart(), save() (+3 more)

### Community 27 - "output.rs"
Cohesion: 0.16
Nodes (19): finalize(), finalize_dir_memberi_sufiks(), finalize_file_menimpa_placeholder_bukan_berkas_pengguna(), is_windows_reserved(), MAX_STEM_CHARS, MAX_SUFFIX_TRIES, nama_cadangan_windows_diberi_awalan(), OutKind (+11 more)

### Community 28 - "intake.ts"
Cohesion: 0.15
Nodes (22): useFileDrop(), Candidate, extFromMime(), extOf(), filesFromClipboard(), hasFiles(), isEditableTarget(), isSupportedExt() (+14 more)

### Community 29 - "preact"
Cohesion: 0.17
Nodes (9): preact, ModuleDef, MODULES, BrightnessModule(), apply(), PRESETS, cache, ModuleHost() (+1 more)

### Community 30 - "geometry.rs"
Cohesion: 0.15
Nodes (26): anchored_resize_clamps_at_edges(), anchored_resize_keeps_center(), anchored_x(), Area, clamp_into(), ease_out_cubic(), easing_endpoints(), free_position_is_clamped_inside_area() (+18 more)

### Community 31 - "clipboard/mod.rs"
Cohesion: 0.09
Nodes (18): ClipItemDto, data_uri(), DEBOUNCE, EVENT, Flaky, fs_count(), Inner, MemKeys (+10 more)

### Community 32 - "sysmon.rs"
Cohesion: 0.10
Nodes (28): nowplaying_control(), nowplaying_open_uri(), nowplaying_set_volume(), nowplaying_state(), nowplaying_volume(), setup(), Snapshot, unsupported() (+20 more)

### Community 33 - "overlay/main.tsx"
Cohesion: 0.11
Nodes (25): ColorFormat, formatColor(), FORMATS, hue(), inkOn(), Rgb, toHex(), toHsl() (+17 more)

### Community 34 - "converter/index.tsx"
Cohesion: 0.19
Nodes (8): DropZone(), FileIcon(), Props, UploadIcon(), shortenMiddle(), splitPath(), DropHandlers, Notice

### Community 35 - "todo/index.tsx"
Cohesion: 0.10
Nodes (24): anchors(), api, clearRing(), Editor(), group(), Input, setAnchor(), Task (+16 more)

### Community 36 - "qr/index.tsx"
Cohesion: 0.17
Nodes (13): Maker(), exportAs(), QrModule(), Tab, buildPayload(), classify(), contrast(), Fields (+5 more)

### Community 37 - "pomodoro.ts"
Cohesion: 0.15
Nodes (24): act(), fmt(), ICON, Phase, PHASE_LABEL, pomo, PomoConfig, PomoSnap (+16 more)

### Community 38 - "controller.ts"
Cohesion: 0.18
Nodes (20): converterApi, JobStatus(), label(), OutputFolder(), actions, dispatch(), subs, syncIndicator() (+12 more)

### Community 39 - "job.rs"
Cohesion: 0.24
Nodes (6): antrean_membatasi_konkurensi(), DEFAULT_CONCURRENCY, id_unik_dan_cancel_menyalakan_token(), JobHandle, JobRegistry, pembatalan_membangunkan_job_yang_antre()

### Community 40 - "pdf.rs"
Cohesion: 0.16
Nodes (3): convert(), flatten_on_white(), MAX_MEGAPIXELS

### Community 41 - "pdf_docx.rs"
Cohesion: 0.05
Nodes (55): Align, Center, Justify, Left, Right, baris_bersambung_menjadi_satu_paragraf_dan_berhenti_di_baris_pendek(), build_lines(), build_paragraphs() (+47 more)

### Community 42 - "Format"
Cohesion: 0.08
Nodes (37): AUDIO_SOURCES, AUDIO_TARGETS, dokumen_bisa_menjadi_pdf(), dokumen_memiliki_rute_dua_arah(), Engine, Audio, Doc, LibreOffice (+29 more)

### Community 43 - "with"
Cohesion: 0.11
Nodes (17): runs-on, steps, jobs, build, name, on, push, workflow_dispatch (+9 more)

### Community 44 - "Sealer"
Cohesion: 0.18
Nodes (15): kunci_tetap_sama_menghasilkan_sealer_yang_saling_kompatibel(), menolak_kunci_salah_aad_salah_dan_data_diubah(), random_key(), seal_open_bolak_balik_dan_nonce_unik(), Sealer, open(), AAD, bolak_balik_menjaga_urutan_sematan_dan_id_u64_besar() (+7 more)

### Community 45 - "qr.rs"
Cohesion: 0.14
Nodes (16): build(), decode_gray(), ec(), generate_lalu_scan_bolak_balik(), hex(), MAX_FILE_BYTES, MAX_SIDE, MAX_TEXT (+8 more)

### Community 46 - "lifecycle.rs"
Cohesion: 0.21
Nodes (13): build_main(), eligible(), enter_deep_sleep(), is_asleep(), MAIN, RECHECK, shell_activity(), shell_deep_sleep() (+5 more)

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
Nodes (11): islandHold, subs, withHold(), loadPrefs(), savePrefs(), Props, DEFAULT_PREFS, OutputPrefs (+3 more)

### Community 52 - "run"
Cohesion: 0.33
Nodes (8): wake(), init(), Placement, RestoreFree, TopCenter, show(), toggle(), toggle_show()

### Community 53 - "nowplaying.ts"
Cohesion: 0.08
Nodes (56): actionError(), emit(), friendlyError(), ls, music, MusicState, persistHistory(), poll() (+48 more)

### Community 55 - "sysmon/index.tsx"
Cohesion: 0.26
Nodes (8): Card(), gb(), Group, mb(), Sample, SysmonModule(), trimSelf(), TopApps()

### Community 56 - "nowplaying/win.rs"
Cohesion: 0.06
Nodes (30): ART_CACHE, ArtCache, Cmd, Control, SetVolume, State, Volume, collect() (+22 more)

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

### Community 62 - ".apply_patch"
Cohesion: 0.36
Nodes (6): clipboard_set_settings(), clipboard_snapshot(), ClipSettings, ClipSettingsPatch, ClipSnapshot, keychain_tak_tersedia_menolak_persist_dan_start_tetap_aman()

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
Cohesion: 0.13
Nodes (16): FormatSelect(), openMenu(), step(), Props, SelectOption, KIND, kindOf(), TargetPicker() (+8 more)

### Community 75 - "App"
Cohesion: 0.18
Nodes (20): App(), armOpen(), choose(), hover(), isOpen(), mustStay(), onDown(), onEnter() (+12 more)

### Community 76 - "IslandBar.tsx"
Cohesion: 0.21
Nodes (9): useIndicators(), clock(), IslandBar(), badge(), liveOf(), tip(), Props, today() (+1 more)

### Community 77 - "ClipState"
Cohesion: 0.23
Nodes (9): clipboard_clear(), clipboard_paste(), clipboard_pin(), clipboard_remove(), clipboard_text(), clipboard_thumb(), ClipState, lock() (+1 more)

### Community 78 - "generate.ts"
Cohesion: 0.26
Nodes (11): asText(), buildGeneratorRequest(), extractObject(), GenerateInput, KEY_ALIASES, normKey(), parseGenerated(), SYSTEM() (+3 more)

### Community 79 - "Storage"
Cohesion: 0.15
Nodes (14): blocking(), kunci_secret_ditolak_untuk_perintah_webview_tetapi_boleh_untuk_kode_rust(), kv_delete(), kv_get(), kv_set(), MAX_KEY_LEN, MAX_VALUE_BYTES, reject_secret() (+6 more)

### Community 81 - "Scanner"
Cohesion: 0.32
Nodes (6): highlight(), Result(), Scanner(), fromClipboard(), fromFile(), run()

### Community 82 - "SegmentField.tsx"
Cohesion: 0.29
Nodes (3): Props, MAX_FIELD_CHARS, Segment

### Community 83 - "JobEvent"
Cohesion: 0.29
Nodes (7): JobEvent, Cancelled, Complete, Error, Progress, Queued, Started

### Community 84 - "scripts"
Cohesion: 0.33
Nodes (6): scripts, build, dev, test:web, web:build, web:dev

### Community 86 - "scheduler.rs"
Cohesion: 0.18
Nodes (9): backoff_saat_tenggat_tidak_maju(), MAX_PARK, now_ms(), poke(), Scheduler, spin_backoff(), start(), Timed (+1 more)

### Community 87 - "@tauri-apps/plugin-dialog"
Cohesion: 0.50
Nodes (4): dependencies, preact@^10.19.3, @tauri-apps/plugin-dialog@^2.0.0, @tauri-apps/plugin-dialog

### Community 90 - "WebviewWindow"
Cohesion: 0.20
Nodes (15): active_area(), animate_to(), Mode, Expanded, Pill, on_display_changed(), on_moved(), place() (+7 more)

### Community 91 - "privacy.rs"
Cohesion: 0.18
Nodes (16): blocks_recording(), can_include_in_history_dword_dan_gagal_tertutup(), DENY_APPS, denylist_aplikasi(), fmts(), format_sensitif_tak_peka_huruf_besar_kecil(), has_sensitive_format(), history_blocked_by_dword() (+8 more)

### Community 92 - "pdf.rs"
Cohesion: 0.21
Nodes (8): convert(), MAX_EXPORT_PAGES, Pages, All, First, plan_page(), render_page(), RenderPlan

### Community 93 - "lib.rs"
Cohesion: 0.29
Nodes (4): run(), init(), setup(), urutan_daftar_dan_tenggat_pengingat()

### Community 96 - "decode_rgba"
Cohesion: 0.53
Nodes (4): decode_rgba(), qr_scan_clipboard(), qr_scan_file(), remember()

## Knowledge Gaps
- **110 isolated node(s):** `InvalidSize`, `TooLarge`, `Api`, `BadClientId`, `Browser` (+105 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 668 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **17 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `preact` connect `preact` to `draft.ts`, `ClipRow.tsx`, `spotify/state.ts`, `package.json`, `settings/index.tsx`, `intake.ts`, `overlay/main.tsx`, `todo/index.tsx`, `qr/index.tsx`, `pomodoro.ts`, `controller.ts`, `converter/api.ts`, `nowplaying.ts`, `sysmon/index.tsx`, `indicators.ts`, `DrawPad.tsx`, `preact`, `anatomy/index.tsx`, `TargetPicker.tsx`, `App`, `IslandBar.tsx`, `SegmentField.tsx`, `@tauri-apps/plugin-dialog`?**
  _High betweenness centrality (0.078) - this node is a cross-community bridge._
- **What connects `InvalidSize`, `TooLarge`, `Api` to the rest of the system?**
  _110 weakly-connected nodes found - possible missing edges._
- **Should `capture.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10256410256410256 - nodes in this community are weakly interconnected._
- **Why does `Storage` connect `Storage` to `pomodoro.rs`, `window_manager.rs`, `llm/mod.rs`, `spotify/mod.rs`, `todo.rs`, `boot`, `Sealer`, `lifecycle.rs`, `ShellState`, `lib.rs`, `clipboard/mod.rs`?**
  _High betweenness centrality (0.032) - this node is a cross-community bridge._
- **Should `ClipRow.tsx` be split into smaller, more focused modules?**
  _Cohesion score 0.05160628844839371 - nodes in this community are weakly interconnected._
- **Why does `ConvError` connect `ConvError` to `pdf.rs`, `pdf_docx.rs`, `doc.rs`, `staging.rs`, `converter/mod.rs`, `audio.rs`, `pdf.rs`?**
  _High betweenness centrality (0.022) - this node is a cross-community bridge._
- **Should `pomodoro.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09503843466107617 - nodes in this community are weakly interconnected._