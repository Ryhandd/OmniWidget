//! Window manager: mode Pill/Expanded yang selalu MENEMPEL di tengah salah satu sisi work area
//! (atas/kanan/bawah/kiri; taskbar dikecualikan). Tidak ada posisi bebas: drag dilepas = pindah ke
//! sisi terdekat. Gaya floating (berjarak dari tepi) atau anchored (rapat ke tepi).
//! Matematika murni ada di `geometry.rs` (teruji). Mode ketiga, Deep Sleep, ada di `lifecycle.rs`.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Monitor, PhysicalPosition, PhysicalSize, State, WebviewWindow};

use crate::core::geometry::{self, Area, Edge};
use crate::core::lifecycle;
use crate::core::state::{Layout, ShellState};

/// Jarak dari tepi layar untuk gaya floating island.
pub const FLOAT_MARGIN_DIP: f64 = 10.0;
const SETTLE_MS: u64 = 140;
const SNAP_ANIM_MS: u64 = 180;
const FRAME_MS: u64 = 16;

/// Ketebalan baris island: horizontal (atas/bawah) dan vertikal (kiri/kanan, perlu ruang untuk jam).
pub const PILL_THICK_H_DIP: f64 = 38.0;
pub const PILL_THICK_V_DIP: f64 = 46.0;
pub const PILL_LEN_MIN_DIP: u32 = 120;
pub const PILL_LEN_MAX_DIP: u32 = 900;
pub const EXPANDED_H_DIP: (f64, f64) = (560.0, 600.0);
pub const EXPANDED_V_DIP: (f64, f64) = (610.0, 560.0);
/// Panjang baris island terakhir yang dilaporkan UI (DIP), per orientasi. Bertahan selama proses hidup.
static PILL_LEN_H: AtomicU32 = AtomicU32::new(470);
static PILL_LEN_V: AtomicU32 = AtomicU32::new(320);

/// true selama gerakan berasal dari kode kita sendiri (agar tidak memicu snap lagi).
static PROGRAMMATIC: AtomicBool = AtomicBool::new(false);
/// Generasi debounce event Moved.
static MOVE_GEN: AtomicU64 = AtomicU64::new(0);
/// Generasi animasi: animasi baru membatalkan yang lama (tanpa jitter).
static ANIM_GEN: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Pill,
    Expanded,
}

impl Mode {
    /// Ukuran jendela (DIP) untuk mode ini di sisi `edge`.
    pub fn size_dip(self, edge: Edge) -> (f64, f64) {
        match (self, edge.is_vertical()) {
            (Mode::Pill, false) => (PILL_LEN_H.load(Ordering::Relaxed) as f64, PILL_THICK_H_DIP),
            (Mode::Pill, true) => (PILL_THICK_V_DIP, PILL_LEN_V.load(Ordering::Relaxed) as f64),
            (Mode::Expanded, false) => EXPANDED_H_DIP,
            (Mode::Expanded, true) => EXPANDED_V_DIP,
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "pill" => Some(Mode::Pill),
            "expanded" => Some(Mode::Expanded),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Pill => "pill",
            Mode::Expanded => "expanded",
        }
    }
}

fn margin(st: &ShellState) -> f64 {
    match st.layout() {
        Layout::Floating => FLOAT_MARGIN_DIP,
        Layout::Anchored => 0.0,
    }
}

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

fn monitor_area(m: &Monitor) -> Area {
    let wa = m.work_area();
    Area { x: wa.position.x, y: wa.position.y, w: wa.size.width as i32, h: wa.size.height as i32, scale: m.scale_factor() }
}

fn all_areas(app: &AppHandle) -> Vec<Area> {
    app.available_monitors().map(|v| v.iter().map(monitor_area).collect()).unwrap_or_default()
}

/// Work area monitor yang memuat titik tengah jendela (terdekat bila di celah antar monitor).
fn active_area(win: &WebviewWindow) -> Result<Area, String> {
    let pos = win.outer_position().map_err(err)?;
    let size = win.outer_size().map_err(err)?;
    let (cx, cy) = (pos.x + size.width as i32 / 2, pos.y + size.height as i32 / 2);
    if let Some(a) = geometry::nearest_area(&all_areas(win.app_handle()), cx, cy) {
        return Ok(a);
    }
    let m = win.primary_monitor().map_err(err)?.ok_or("Tidak ada monitor")?;
    Ok(monitor_area(&m))
}

/// Monitor tempat kursor berada (untuk hotkey/tray); None bila tak diketahui.
fn cursor_area(app: &AppHandle) -> Option<Area> {
    let c = app.cursor_position().ok()?;
    geometry::nearest_area(&all_areas(app), c.x as i32, c.y as i32)
}

fn release_programmatic_later() {
    // Event Moved dari gerakan kita tiba asinkron; beri jeda sebelum flag dilepas.
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(250));
        PROGRAMMATIC.store(false, Ordering::Relaxed);
    });
}

fn animate_to(win: &WebviewWindow, tx: i32, ty: i32, ms: u64) -> Result<(), String> {
    let gen = ANIM_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    PROGRAMMATIC.store(true, Ordering::Relaxed);
    if ms == 0 {
        win.set_position(PhysicalPosition::new(tx, ty)).map_err(err)?;
        release_programmatic_later();
        return Ok(());
    }
    let from = win.outer_position().map_err(err)?;
    let steps = (ms / FRAME_MS).max(1);
    let win = win.clone();
    std::thread::spawn(move || {
        for i in 1..=steps {
            if ANIM_GEN.load(Ordering::SeqCst) != gen {
                return; // digantikan animasi lain
            }
            let e = geometry::ease_out_cubic(i as f64 / steps as f64);
            let x = from.x as f64 + (tx - from.x) as f64 * e;
            let y = from.y as f64 + (ty - from.y) as f64 * e;
            let _ = win.set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32));
            std::thread::sleep(Duration::from_millis(FRAME_MS));
        }
        if ANIM_GEN.load(Ordering::SeqCst) == gen {
            let _ = win.set_position(PhysicalPosition::new(tx, ty));
            release_programmatic_later();
        }
    });
    Ok(())
}


/// Tempatkan jendela (ukuran sekarang) di tengah sisi tersimpan pada monitor `area`.
fn snap_in(win: &WebviewWindow, area: Area, anim_ms: u64) -> Result<(), String> {
    let st = win.state::<ShellState>();
    let size = win.outer_size().map_err(err)?;
    // Jendela yang belum pernah tampil bisa melaporkan ukuran 0 (Linux/GTK): pakai ukuran mode.
    let wh = if size.width == 0 || size.height == 0 {
        let (dw, dh) = st.mode.lock().unwrap().size_dip(st.edge());
        ((dw * area.scale).round() as i32, (dh * area.scale).round() as i32)
    } else {
        (size.width as i32, size.height as i32)
    };
    let (x, y) = geometry::edge_anchor(area, st.edge(), wh.0, wh.1, margin(&st));
    animate_to(win, x, y, anim_ms)
}

pub fn snap_to_edge(win: &WebviewWindow, anim_ms: u64) -> Result<(), String> {
    snap_in(win, active_area(win)?, anim_ms)
}

/// Dipanggil dari WindowEvent::Moved; di-debounce, lalu tempel ke sisi terdekat.
pub fn on_moved(win: &WebviewWindow) {
    if PROGRAMMATIC.load(Ordering::Relaxed) {
        return;
    }
    let gen = MOVE_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    let win = win.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(SETTLE_MS));
        if MOVE_GEN.load(Ordering::SeqCst) != gen || PROGRAMMATIC.load(Ordering::Relaxed) {
            return;
        }
        let _ = settle_after_drag(&win);
    });
}

/// Drag dilepas: sisi terdekat dari titik tengah jendela menjadi sisi baru (tersimpan).
fn settle_after_drag(win: &WebviewWindow) -> Result<(), String> {
    let st = win.state::<ShellState>();
    st.touch();
    let area = active_area(win)?;
    let pos = win.outer_position().map_err(err)?;
    let size = win.outer_size().map_err(err)?;
    let (cx, cy) = (pos.x + size.width as i32 / 2, pos.y + size.height as i32 / 2);
    let edge = geometry::nearest_edge(area, cx, cy);
    if edge != st.edge() {
        apply_dock(win, Some(edge), None)
    } else {
        snap_in(win, area, SNAP_ANIM_MS)
    }
}

/// Resolusi/DPI berubah: tempel ulang ke sisi tersimpan.
pub fn on_display_changed(win: &WebviewWindow) {
    let _ = snap_to_edge(win, 0);
}

/// Ganti ukuran sesuai mode & sisi, lalu tempel ke tengah sisi tersebut.
pub fn set_mode(win: &WebviewWindow, mode: Mode) -> Result<(), String> {
    let st = win.state::<ShellState>();
    let area = active_area(win)?;
    let (dw, dh) = mode.size_dip(st.edge());
    let (nw, nh) = ((dw * area.scale).round() as i32, (dh * area.scale).round() as i32);
    let size = win.outer_size().map_err(err)?;
    *st.mode.lock().unwrap() = mode;
    st.touch();
    if size.width as i32 == nw && size.height as i32 == nh {
        // Sudah berukuran benar (mis. hover berulang): tanpa operasi jendela.
        return Ok(());
    }

    PROGRAMMATIC.store(true, Ordering::Relaxed);
    ANIM_GEN.fetch_add(1, Ordering::SeqCst); // batalkan animasi snap yang masih berjalan
    win.set_size(PhysicalSize::new(nw as u32, nh as u32)).map_err(err)?;
    // OS/toolkit bisa menolak ukuran tertentu (mis. GTK memberi minimum): jangkar dihitung dari ukuran
    // yang BENAR-BENAR dipakai. Di Linux/GTK resize asinkron: tunggu sebentar (maks ~60 ms).
    let old = (size.width as i32, size.height as i32);
    let mut actual = old;
    for _ in 0..12 {
        actual = win.outer_size().map(|s| (s.width as i32, s.height as i32)).unwrap_or((nw, nh));
        if actual != old || old == (nw, nh) {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let (x, y) = geometry::edge_anchor(area, st.edge(), actual.0, actual.1, margin(&st));
    win.set_position(PhysicalPosition::new(x, y)).map_err(err)?;
    release_programmatic_later();
    Ok(())
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DockInfo {
    pub edge: &'static str,
    pub layout: &'static str,
}

pub fn dock_info(st: &ShellState) -> DockInfo {
    DockInfo { edge: st.edge().as_str(), layout: st.layout().as_str() }
}

/// Ubah sisi dan/atau gaya, simpan, beri tahu UI, lalu ukur ulang + tempel.
fn apply_dock(win: &WebviewWindow, edge: Option<Edge>, layout: Option<Layout>) -> Result<(), String> {
    let st = win.state::<ShellState>();
    let storage = win.state::<crate::core::storage::Storage>();
    if let Some(e) = edge {
        st.set_edge(&storage, e);
    }
    if let Some(l) = layout {
        st.set_layout(&storage, l);
    }
    let _ = win.emit("shell://dock", dock_info(&st));
    let mode = *st.mode.lock().unwrap();
    set_mode(win, mode)?;
    snap_to_edge(win, SNAP_ANIM_MS)
}

/// Tampilkan di monitor tempat kursor berada (hotkey/tray), lalu fokus.
pub fn show(win: &WebviewWindow) {
    let area = cursor_area(win.app_handle()).map(Ok).unwrap_or_else(|| active_area(win));
    if let Ok(a) = area {
        let _ = snap_in(win, a, 0);
    }
    let _ = win.show();
    let _ = win.set_focus();
    win.state::<ShellState>().touch();
}

pub fn toggle(app: &AppHandle) {
    match app.get_webview_window(lifecycle::MAIN) {
        None => lifecycle::wake(app), // Deep Sleep: bangun lalu Pill di sisi tersimpan
        Some(w) => {
            if w.is_visible().unwrap_or(false) && w.is_focused().unwrap_or(false) {
                let _ = w.hide();
            } else {
                show(&w);
                // Dipanggil lewat hotkey/tray (keyboard): UI langsung membuka panel & menahannya sampai blur/Esc.
                let _ = w.emit("shell://summon", ());
            }
        }
    }
}

/// Instance kedua dijalankan (klik ikon lagi): munculkan widget, bangunkan bila Deep Sleep.
pub fn toggle_show(app: &AppHandle) {
    match app.get_webview_window(lifecycle::MAIN) {
        None => lifecycle::wake(app),
        Some(w) => show(&w),
    }
}

/// `width` (DIP, opsional) = panjang baris island hasil ukur di UI; `vertical` = diukur pada
/// orientasi kiri/kanan. Diabaikan untuk Expanded. async: menunggu resize tidak menahan event loop.
#[tauri::command]
pub async fn window_set_mode(
    window: WebviewWindow,
    mode: String,
    width: Option<f64>,
    vertical: Option<bool>,
) -> Result<(), String> {
    let m = Mode::parse(&mode).ok_or("Mode tidak dikenal")?;
    if let (Mode::Pill, Some(w)) = (m, width) {
        if w.is_finite() {
            let len = (w.ceil() as u32).clamp(PILL_LEN_MIN_DIP, PILL_LEN_MAX_DIP);
            let vertical = vertical.unwrap_or(false);
            (if vertical { &PILL_LEN_V } else { &PILL_LEN_H }).store(len, Ordering::Relaxed);
            // Ukuran dari orientasi lama (UI belum sempat menata ulang): simpan, tapi jangan dipakai sekarang.
            if vertical != window.state::<ShellState>().edge().is_vertical() {
                return Ok(());
            }
        }
    }
    set_mode(&window, m)
}

/// Pengaman auto-collapse: dipanggil SEKALI oleh UI bila event pointerleave mungkin terlewat
/// (kursor keluar sangat cepat di tepi jendela). Bukan polling.
#[tauri::command]
pub fn window_cursor_inside(window: WebviewWindow) -> bool {
    let (Ok(c), Ok(p), Ok(s)) = (window.cursor_position(), window.outer_position(), window.outer_size()) else {
        return true; // tidak tahu -> jangan menutup paksa
    };
    let (x, y) = (c.x as i32, c.y as i32);
    x >= p.x && y >= p.y && x < p.x + s.width as i32 && y < p.y + s.height as i32
}

#[tauri::command]
pub fn window_snap(window: WebviewWindow) -> Result<(), String> {
    snap_to_edge(&window, SNAP_ANIM_MS)
}

#[tauri::command]
pub fn window_get_dock(state: State<'_, ShellState>) -> DockInfo {
    dock_info(&state)
}

/// Pilih sisi (`top`/`right`/`bottom`/`left`) dan/atau gaya (`floating`/`anchored`).
#[tauri::command]
pub async fn window_set_dock(window: WebviewWindow, edge: Option<String>, layout: Option<String>) -> Result<DockInfo, String> {
    let edge = edge.map(|e| Edge::parse(&e).ok_or("Sisi tidak dikenal")).transpose()?;
    let layout = layout.map(|l| Layout::parse(&l).ok_or("Gaya tidak dikenal")).transpose()?;
    apply_dock(&window, edge, layout)?;
    Ok(dock_info(&window.state::<ShellState>()))
}
