pub mod core;
pub mod plugins;

use tauri::Manager;
use tauri_plugin_global_shortcut::{Builder as ShortcutBuilder, ShortcutState};

use crate::core::{lifecycle, state::ShellState, storage::Storage, tray, window_manager};

/// Berkas log startup/crash. Build rilis Windows tidak punya konsol, jadi galat yang dulu hanya
/// `eprintln!` hilang begitu saja: tulis juga ke sini agar penyebab "aplikasi tidak mau terbuka" terlihat.
fn log_path() -> std::path::PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("com.omniwidget.app");
    let _ = std::fs::create_dir_all(&base);
    base.join("omniwidget.log")
}

pub(crate) fn log_line(msg: &str) {
    use std::io::Write;
    eprintln!("[omniwidget] {msg}");
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(log_path()) {
        let _ = writeln!(f, "[{secs}] {msg}");
    }
}

/// Modul pelengkap yang gagal disiapkan tidak boleh membuat seluruh aplikasi gagal terbuka.
fn soft<E: std::fmt::Display>(name: &str, r: Result<(), E>) {
    if let Err(e) = r {
        log_line(&format!("setup {name} gagal, modul dilewati: {e}"));
    }
}

/// Hotkey toggle widget. Kombinasi yang sudah dipegang aplikasi lain dilewati (dicatat ke log),
/// lalu dicoba cadangan; widget tetap bisa dibuka lewat tray walau semuanya gagal.
const HOTKEYS: [&str; 3] = ["ctrl+alt+space", "ctrl+alt+w", "ctrl+shift+alt+space"];

fn register_hotkey(app: &tauri::AppHandle) {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;
    for key in HOTKEYS {
        match app.global_shortcut().register(key) {
            Ok(()) => {
                if key != HOTKEYS[0] {
                    log_line(&format!("hotkey {} dipakai aplikasi lain, memakai {key}", HOTKEYS[0]));
                }
                return;
            }
            Err(e) => log_line(&format!("hotkey {key} gagal didaftarkan: {e}")),
        }
    }
    log_line("tidak ada hotkey yang bisa didaftarkan; buka widget lewat ikon tray");
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log_line(&format!("PANIC: {info}"));
        default_hook(info);
    }));

    let app = tauri::Builder::default()
        // Harus plugin PERTAMA: instance kedua langsung keluar dan memunculkan widget yang sudah jalan.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| window_manager::toggle_show(app)))
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--autostart"])))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(
            // Hotkey TIDAK didaftarkan di sini: bila kombinasi sudah dipakai aplikasi lain, inisialisasi
            // plugin gagal dan seluruh aplikasi panic sebelum jendela muncul. Didaftarkan di `setup`.
            ShortcutBuilder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state == ShortcutState::Pressed {
                        window_manager::toggle(app);
                    }
                })
                .build(),
        )
        .on_window_event(|window, event| {
            // Overlay capture: Destroyed ditangani per jendela di `capture_start` (sadar token sesi).
            if window.label() == crate::plugins::capture::OVERLAY {
                return;
            }
            if window.label() != lifecycle::MAIN {
                return;
            }
            let Some(w) = window.app_handle().get_webview_window(window.label()) else { return };
            match event {
                tauri::WindowEvent::Moved(_) => window_manager::on_moved(&w),
                tauri::WindowEvent::ScaleFactorChanged { .. } => window_manager::on_display_changed(&w),
                _ => {}
            }
        })
        .setup(|app| {
            app.manage(ShellState::new());
            // SQLite (WAL) di app_data: draft & pengaturan modul. Dibuka sekali; dilepas bersama proses.
            let db_path = app.path().app_data_dir()?.join("omniwidget.db");
            let storage = Storage::open(&db_path).map_err(|e| {
                log_line(&format!("database {} tidak bisa dibuka: {e}", db_path.display()));
                e
            })?;
            app.manage(storage);
            // Pengaturan shell (sleep, sisi tempel, gaya, island) dari kv.
            app.state::<ShellState>().load_persisted(&app.state::<Storage>());
            // Satu timer untuk reminder & Pomodoro (TDD 4.3/4.4).
            app.manage(crate::core::scheduler::Scheduler::new());
            app.manage(crate::plugins::capture::CaptureState::default());
            app.manage(crate::plugins::qr::QrState::default());
            app.manage(crate::plugins::sysmon::SysState::default());
            // Modul di bawah ini pelengkap: galat dicatat ke omniwidget.log, widget tetap terbuka.
            soft("todo", crate::plugins::todo::setup(app.handle()));
            soft("pomodoro", crate::plugins::pomodoro::setup(app.handle()));
            crate::core::scheduler::start(app.handle());
            // Clipboard Manager: resident (watcher event-driven), butuh Storage di atas.
            soft("clipboard", crate::plugins::clipboard::setup(app.handle()));
            crate::plugins::converter::setup(app.handle());
            soft("spotify", crate::plugins::spotify::setup(app.handle()));
            // Now-playing Spotify Free lewat Windows SMTC (tanpa Premium).
            soft("nowplaying", crate::plugins::nowplaying::setup(app.handle()));
            soft("tray", tray::init(app.handle()));
            lifecycle::spawn_idle_watcher(app.handle().clone());
            // Penjaga RAM: kembalikan working set ke OS saat memori sistem menekan, tanpa menutup widget.
            crate::plugins::sysmon::spawn_memory_guard(app.handle().clone());
            register_hotkey(app.handle());
            // Jendela dibuat tersembunyi (tauri.conf.json): posisikan dulu, baru tampil -> tanpa kedip.
            if let Some(w) = app.get_webview_window(lifecycle::MAIN) {
                window_manager::show(&w);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            window_manager::window_set_mode,
            window_manager::window_snap,
            window_manager::window_get_dock,
            window_manager::window_set_dock,
            window_manager::window_cursor_inside,
            lifecycle::shell_activity,
            lifecycle::shell_get_state,
            lifecycle::shell_set_sleep_after,
            lifecycle::shell_set_island_behavior,
            lifecycle::shell_deep_sleep,
            crate::plugins::converter::converter_probe,
            crate::plugins::converter::converter_start,
            crate::plugins::converter::converter_cancel,
            crate::plugins::converter::converter_open,
            crate::plugins::converter::staging::converter_stage_upload,
            crate::plugins::llm::llm_get_config,
            crate::plugins::llm::llm_set_config,
            crate::plugins::llm::llm_complete,
            crate::plugins::spotify::spotify_status,
            crate::plugins::spotify::spotify_set_client_id,
            crate::plugins::spotify::spotify_login,
            crate::plugins::spotify::spotify_login_cancel,
            crate::plugins::spotify::spotify_logout,
            crate::plugins::spotify::spotify_player,
            crate::plugins::spotify::spotify_devices,
            crate::plugins::spotify::spotify_control,
            crate::plugins::spotify::spotify_cover,
            crate::plugins::nowplaying::nowplaying_state,
            crate::plugins::nowplaying::nowplaying_control,
            crate::plugins::nowplaying::nowplaying_volume,
            crate::plugins::nowplaying::nowplaying_set_volume,
            crate::plugins::nowplaying::nowplaying_open_uri,
            crate::core::storage::kv_get,
            crate::core::storage::kv_set,
            crate::core::storage::kv_delete,
            crate::core::clipboard::clipboard_write,
            crate::plugins::clipboard::clipboard_snapshot,
            crate::plugins::clipboard::clipboard_thumb,
            crate::plugins::clipboard::clipboard_text,
            crate::plugins::clipboard::clipboard_paste,
            crate::plugins::clipboard::clipboard_pin,
            crate::plugins::clipboard::clipboard_remove,
            crate::plugins::clipboard::clipboard_clear,
            crate::plugins::clipboard::clipboard_set_settings,
            crate::core::autostart::app_autostart_get,
            crate::core::autostart::app_autostart_set,
            crate::plugins::todo::todo_list,
            crate::plugins::todo::todo_add,
            crate::plugins::todo::todo_update,
            crate::plugins::todo::todo_set_done,
            crate::plugins::todo::todo_snooze,
            crate::plugins::todo::todo_delete,
            crate::plugins::todo::todo_clear_done,
            crate::plugins::pomodoro::pomo_get,
            crate::plugins::pomodoro::pomo_start,
            crate::plugins::pomodoro::pomo_pause,
            crate::plugins::pomodoro::pomo_skip,
            crate::plugins::pomodoro::pomo_reset,
            crate::plugins::pomodoro::pomo_set_config,
            crate::plugins::brightness::brightness_get,
            crate::plugins::brightness::brightness_set,
            crate::plugins::volume::system_volume_get,
            crate::plugins::volume::system_volume_set,
            crate::plugins::volume::system_volume_mute,
            crate::plugins::capture::capture_start,
            crate::plugins::capture::capture_patch,
            crate::plugins::capture::capture_pick,
            crate::plugins::capture::capture_qr,
            crate::plugins::capture::capture_annotate,
            crate::plugins::capture::capture_close,
            crate::plugins::capture::capture_recent,
            crate::plugins::qr::qr_generate,
            crate::plugins::qr::qr_export,
            crate::plugins::qr::qr_scan_file,
            crate::plugins::qr::qr_scan_clipboard,
            crate::plugins::qr::qr_take_last,
            crate::plugins::qr::qr_open_url,
            crate::plugins::sysmon::sysmon_sample,
            crate::plugins::sysmon::sysmon_top,
            crate::plugins::sysmon::sysmon_close,
            crate::plugins::sysmon::sysmon_trim_self,
            crate::plugins::sysmon::sysmon_stop,
        ])
        .build(tauri::generate_context!())
        .expect("error while building omniwidget application");

    app.run(|app, event| match event {
        // Deep Sleep menghancurkan jendela terakhir; itu BUKAN permintaan keluar dari pengguna.
        // Keluar eksplisit (tray "Keluar" -> app.exit(0)) membawa code = Some(0) dan tetap lolos.
        tauri::RunEvent::ExitRequested { code, api, .. } => {
            if code.is_none() {
                api.prevent_exit();
            }
        }
        // Keluar sungguhan (bukan Deep Sleep): terapkan "bersihkan saat keluar" & simpan/bersihkan riwayat.
        tauri::RunEvent::Exit => crate::plugins::clipboard::on_exit(app),
        _ => {}
    });
}
