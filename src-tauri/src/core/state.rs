//! State shell bersama (sumber kebenaran di Rust). WebView hanyalah view yang boleh dibuang:
//! mode, sisi tempel (dock), dan pengaturan sleep tetap hidup di sini saat Deep Sleep.

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread::Thread;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager};

use crate::core::geometry::Edge;
use crate::core::storage::Storage;
use crate::core::window_manager::Mode;

// Kunci kv untuk pengaturan shell yang harus bertahan setelah restart.
const KEY_SLEEP_SECS: &str = "shell.sleep_after_secs";
const KEY_EDGE: &str = "shell.dock_edge";
const KEY_LAYOUT: &str = "shell.dock_layout";
const KEY_ISLAND: &str = "shell.island_behavior";

/// Default: Deep Sleep otomatis nonaktif (0 = nonaktif) agar widget tidak hilang sendiri.
/// Pengguna tetap bisa mengaktifkannya lewat Pengaturan, dan tidur manual tetap tersedia.
pub const DEFAULT_SLEEP_SECS: u64 = 0;

pub struct ShellState {
    pub mode: Mutex<Mode>,
    /// Sisi layar tempat widget menempel (atas/kanan/bawah/kiri). Tidak ada posisi bebas.
    edge: Mutex<Edge>,
    /// Gaya tampilan: floating island (berjarak dari tepi) atau anchored (menempel rapat ke tepi).
    layout: Mutex<Layout>,
    pub sleep_after_secs: AtomicU64,
    pub asleep: AtomicBool,
    /// Jumlah pekerjaan latar yang membutuhkan WebView tetap hidup (mis. konversi). > 0 = jangan tidur.
    holds: AtomicUsize,
    last_activity: Mutex<Instant>,
    watcher: Mutex<Option<Thread>>,
    /// Mode tampilan pill saat ciut. Default = hover-only (cuma jam).
    island_open_behavior: Mutex<String>,
    /// Pengguna pernah menyimpan perilaku island (bukan sekadar default).
    island_saved: AtomicBool,
}

impl ShellState {
    pub fn new() -> Self {
        Self {
            mode: Mutex::new(Mode::Pill),
            edge: Mutex::new(Edge::Top),
            layout: Mutex::new(Layout::Floating),
            sleep_after_secs: AtomicU64::new(DEFAULT_SLEEP_SECS),
            asleep: AtomicBool::new(false),
            holds: AtomicUsize::new(0),
            last_activity: Mutex::new(Instant::now()),
            watcher: Mutex::new(None),
            island_open_behavior: Mutex::new(Self::ISLAND_HOVER_ONLY.to_string()),
            island_saved: AtomicBool::new(false),
        }
    }

    pub fn touch(&self) {
        *self.last_activity.lock().unwrap() = Instant::now();
    }

    pub fn idle_for(&self) -> Duration {
        self.last_activity.lock().unwrap().elapsed()
    }

    pub fn set_watcher(&self, t: Thread) {
        *self.watcher.lock().unwrap() = Some(t);
    }

    /// Bangunkan thread idle-watcher agar menghitung ulang tenggat (setelah wake / ubah pengaturan).
    pub fn wake_watcher(&self) {
        if let Some(t) = self.watcher.lock().unwrap().as_ref() {
            t.unpark();
        }
    }

    /// Ada pekerjaan latar yang menahan Deep Sleep?
    pub fn is_busy(&self) -> bool {
        self.holds.load(Ordering::SeqCst) > 0
    }

    pub fn acquire_hold(&self) {
        self.holds.fetch_add(1, Ordering::SeqCst);
    }

    /// Lepas satu tahanan. Saat yang terakhir lepas, hitung mundur idle dimulai ulang dari SEKARANG
    /// (bukan dari interaksi terakhir yang bisa sudah puluhan menit lalu), lalu watcher dibangunkan.
    pub fn release_hold(&self) {
        let prev = self.holds.fetch_sub(1, Ordering::SeqCst);
        debug_assert!(prev > 0, "release_hold tanpa acquire_hold");
        if prev == 1 {
            self.touch();
            self.wake_watcher();
        }
    }

    /// Muat pengaturan tersimpan (dipanggil sekali di setup). Nilai rusak/tak ada = default.
    pub fn load_persisted(&self, storage: &Storage) {
        let get = |k: &str| storage.get(k).ok().flatten();
        if let Some(v) = get(KEY_SLEEP_SECS).and_then(|v| v.parse::<u64>().ok()) {
            self.sleep_after_secs.store(v.min(24 * 3600), Ordering::Relaxed);
        }
        if let Some(e) = get(KEY_EDGE).and_then(|v| Edge::parse(&v)) {
            *self.edge.lock().unwrap() = e;
        }
        if let Some(l) = get(KEY_LAYOUT).and_then(|v| Layout::parse(&v)) {
            *self.layout.lock().unwrap() = l;
        }
        if let Some(v) = get(KEY_ISLAND).filter(|v| v == Self::ISLAND_AUTO_OPEN || v == Self::ISLAND_HOVER_ONLY) {
            *self.island_open_behavior.lock().unwrap() = v;
            self.island_saved.store(true, Ordering::Relaxed);
        }
    }

    pub fn set_sleep_after_secs(&self, storage: &Storage, secs: u64) {
        self.sleep_after_secs.store(secs, Ordering::Relaxed);
        save(storage, KEY_SLEEP_SECS, &secs.to_string());
    }

    pub fn edge(&self) -> Edge {
        *self.edge.lock().unwrap()
    }

    pub fn layout(&self) -> Layout {
        *self.layout.lock().unwrap()
    }

    pub fn set_edge(&self, storage: &Storage, e: Edge) {
        *self.edge.lock().unwrap() = e;
        save(storage, KEY_EDGE, e.as_str());
    }

    pub fn set_layout(&self, storage: &Storage, l: Layout) {
        *self.layout.lock().unwrap() = l;
        save(storage, KEY_LAYOUT, l.as_str());
    }

    pub fn island_behavior(&self) -> String {
        self.island_open_behavior.lock().unwrap().clone()
    }

    pub fn island_saved(&self) -> bool {
        self.island_saved.load(Ordering::Relaxed)
    }

    pub fn set_island_behavior(&self, storage: &Storage, v: &str) {
        *self.island_open_behavior.lock().unwrap() = v.to_string();
        self.island_saved.store(true, Ordering::Relaxed);
        save(storage, KEY_ISLAND, v);
        self.touch();
    }

    /// Ambang perilaku pill saat widget ciut. `island_auto_open` = island langsung mekar semua
    /// modul kapan saja tanpa perlu hover. `island_hover_only` (default) = cuma jam terlihat
    /// sampai kursor ditaruh ke atas widget, baru island modul muncul.
    pub const ISLAND_AUTO_OPEN: &str = "island_auto_open";
    pub const ISLAND_HOVER_ONLY: &str = "island_hover_only";
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// Pulau mengambang dengan jarak dari tepi layar dan sudut membulat penuh.
    Floating,
    /// Menempel rapat ke tepi layar; sudut yang menyentuh tepi dibuat siku.
    Anchored,
}

impl Layout {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "floating" => Some(Layout::Floating),
            "anchored" => Some(Layout::Anchored),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Layout::Floating => "floating",
            Layout::Anchored => "anchored",
        }
    }
}

/// Gagal simpan tidak fatal: nilai tetap berlaku untuk sesi ini.
fn save(storage: &Storage, key: &str, value: &str) {
    if let Err(e) = storage.set(key, value) {
        eprintln!("[omniwidget] shell: gagal menyimpan {key}: {e}");
    }
}

/// Tahanan Deep Sleep berbasis RAII: selama objek ini hidup, widget tidak akan menghancurkan WebView.
/// Dilepas otomatis saat di-drop (selesai, error, dibatalkan, atau task di-abort) sehingga tidak ada
/// jalur yang lupa melepas. Dapat dipakai modul lain (unduhan, dsb.).
pub struct AwakeGuard {
    app: AppHandle,
}

impl AwakeGuard {
    pub fn acquire(app: &AppHandle) -> Self {
        app.state::<ShellState>().acquire_hold();
        Self { app: app.clone() }
    }
}

impl Drop for AwakeGuard {
    fn drop(&mut self) {
        // try_state: aman bila proses sedang keluar dan state sudah dilepas.
        if let Some(st) = self.app.try_state::<ShellState>() {
            st.release_hold();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn hold_dihitung_dan_idle_diulang_saat_yang_terakhir_lepas() {
        let st = ShellState::new();
        assert!(!st.is_busy());

        st.acquire_hold();
        st.acquire_hold();
        assert!(st.is_busy());

        // Simulasikan konversi panjang: tidak ada interaksi selama beberapa saat.
        std::thread::sleep(Duration::from_millis(60));
        assert!(st.idle_for() >= Duration::from_millis(60));

        st.release_hold();
        assert!(st.is_busy(), "masih ada satu tahanan");
        assert!(st.idle_for() >= Duration::from_millis(60), "belum direset");

        st.release_hold();
        assert!(!st.is_busy());
        assert!(st.idle_for() < Duration::from_millis(50), "idle harus mulai dari nol setelah selesai");
    }

    #[test]
    fn pengaturan_shell_bertahan_setelah_restart() {
        let storage = Storage::open_in_memory().unwrap();
        let st = ShellState::new();
        st.set_sleep_after_secs(&storage, 600);
        st.set_edge(&storage, Edge::Left);
        st.set_layout(&storage, Layout::Anchored);
        st.set_island_behavior(&storage, ShellState::ISLAND_AUTO_OPEN);

        let st2 = ShellState::new();
        st2.load_persisted(&storage);
        assert_eq!(st2.sleep_after_secs.load(Ordering::Relaxed), 600);
        assert_eq!(st2.edge(), Edge::Left);
        assert_eq!(st2.layout(), Layout::Anchored);
        assert_eq!(st2.island_behavior(), ShellState::ISLAND_AUTO_OPEN);

        storage.set(KEY_ISLAND, "ngawur").unwrap();
        let st3 = ShellState::new();
        st3.load_persisted(&storage);
        assert_eq!(st3.island_behavior(), ShellState::ISLAND_HOVER_ONLY, "nilai tak dikenal diabaikan");

        storage.set(KEY_EDGE, "diagonal").unwrap();
        let st4 = ShellState::new();
        st4.load_persisted(&storage);
        assert_eq!(st4.edge(), Edge::Top, "sisi tak dikenal kembali ke default");
    }
}
