//! Geometri murni (tanpa Tauri) untuk menempelkan widget ke salah satu dari empat sisi layar.
//! Semua nilai dalam piksel fisik; konstanta DIP dikalikan `Area::scale` monitor tujuan.
//! Dipisah agar bisa diuji dengan `cargo test` tanpa membuka jendela.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub scale: f64,
}

/// Sisi layar tempat widget menempel. Tidak ada posisi bebas: selalu di tengah salah satu sisi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Top,
    Right,
    Bottom,
    Left,
}

impl Edge {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "top" => Some(Edge::Top),
            "right" => Some(Edge::Right),
            "bottom" => Some(Edge::Bottom),
            "left" => Some(Edge::Left),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Edge::Top => "top",
            Edge::Right => "right",
            Edge::Bottom => "bottom",
            Edge::Left => "left",
        }
    }
    /// Kiri/kanan: baris island berdiri vertikal.
    pub fn is_vertical(self) -> bool {
        matches!(self, Edge::Left | Edge::Right)
    }
}

/// Posisi jendela berukuran `w`x`h` di tengah sisi `edge`, berjarak `margin_dip` dari tepi.
pub fn edge_anchor(area: Area, edge: Edge, w: i32, h: i32, margin_dip: f64) -> (i32, i32) {
    let m = (margin_dip * area.scale).round() as i32;
    let cx = area.x + (area.w - w) / 2;
    let cy = area.y + (area.h - h) / 2;
    let (x, y) = match edge {
        Edge::Top => (cx, area.y + m),
        Edge::Bottom => (cx, area.y + area.h - h - m),
        Edge::Left => (area.x + m, cy),
        Edge::Right => (area.x + area.w - w - m, cy),
    };
    clamp_into(area, x, y, w, h)
}

/// Sisi terdekat dari titik (cx, cy), dinormalisasi terhadap ukuran area agar layar lebar
/// tidak membuat kiri/kanan "terlalu jauh" dibanding atas/bawah.
pub fn nearest_edge(area: Area, cx: i32, cy: i32) -> Edge {
    let fx = ((cx - area.x) as f64 / area.w.max(1) as f64).clamp(0.0, 1.0);
    let fy = ((cy - area.y) as f64 / area.h.max(1) as f64).clamp(0.0, 1.0);
    let cands = [(fy, Edge::Top), (1.0 - fx, Edge::Right), (1.0 - fy, Edge::Bottom), (fx, Edge::Left)];
    cands.iter().copied().fold((f64::MAX, Edge::Top), |best, c| if c.0 < best.0 { c } else { best }).1
}

/// Jaga jendela tetap di dalam area. Jika jendela lebih besar dari area, tempel ke sisi kiri/atas.
pub fn clamp_into(area: Area, x: i32, y: i32, w: i32, h: i32) -> (i32, i32) {
    let max_x = (area.x + area.w - w).max(area.x);
    let max_y = (area.y + area.h - h).max(area.y);
    (x.clamp(area.x, max_x), y.clamp(area.y, max_y))
}

/// Area yang memuat titik (cx, cy); bila di celah antar monitor, yang terdekat.
pub fn nearest_area(areas: &[Area], cx: i32, cy: i32) -> Option<Area> {
    areas
        .iter()
        .map(|a| {
            let dx = (a.x - cx).max(0).max(cx - (a.x + a.w)) as i64;
            let dy = (a.y - cy).max(0).max(cy - (a.y + a.h)) as i64;
            (dx * dx + dy * dy, *a)
        })
        .min_by_key(|(d, _)| *d)
        .map(|(_, a)| a)
}

pub fn ease_out_cubic(t: f64) -> f64 {
    1.0 - (1.0 - t).powi(3)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Layar 1920x1080 dengan taskbar vertikal 48px di kiri (seperti pada screenshot pengguna).
    const WORK_LEFT_BAR: Area = Area { x: 48, y: 0, w: 1872, h: 1080, scale: 1.0 };
    const FULL: Area = Area { x: 0, y: 0, w: 1920, h: 1080, scale: 1.0 };

    #[test]
    fn top_center_uses_work_area_not_full_screen() {
        let (x_work, y) = edge_anchor(WORK_LEFT_BAR, Edge::Top, 280, 36, 8.0);
        let (x_full, _) = edge_anchor(FULL, Edge::Top, 280, 36, 8.0);
        assert_eq!(x_work, 48 + (1872 - 280) / 2); // 844
        assert_eq!(x_full, 820);
        assert_ne!(x_work, x_full);
        assert_eq!(y, 8);
    }

    #[test]
    fn margin_scales_with_dpi() {
        let a = Area { scale: 1.5, ..FULL };
        assert_eq!(edge_anchor(a, Edge::Top, 280, 36, 8.0).1, 12);
    }

    #[test]
    fn edge_anchor_centers_on_each_side() {
        assert_eq!(edge_anchor(FULL, Edge::Top, 280, 36, 8.0), ((1920 - 280) / 2, 8));
        assert_eq!(edge_anchor(FULL, Edge::Bottom, 280, 36, 8.0), ((1920 - 280) / 2, 1080 - 36 - 8));
        assert_eq!(edge_anchor(FULL, Edge::Left, 44, 300, 0.0), (0, (1080 - 300) / 2));
        assert_eq!(edge_anchor(FULL, Edge::Right, 44, 300, 10.0), (1920 - 44 - 10, (1080 - 300) / 2));
        // Taskbar kiri: sisi kiri menempel ke work area, bukan ke layar penuh.
        assert_eq!(edge_anchor(WORK_LEFT_BAR, Edge::Left, 44, 300, 0.0).0, 48);
    }

    #[test]
    fn edge_anchor_stays_inside_small_area() {
        let small = Area { x: 0, y: 0, w: 400, h: 300, scale: 1.0 };
        let (x, y) = edge_anchor(small, Edge::Bottom, 560, 590, 8.0);
        assert_eq!((x, y), (0, 0));
    }

    #[test]
    fn nearest_edge_picks_closest_side() {
        assert_eq!(nearest_edge(FULL, 960, 20), Edge::Top);
        assert_eq!(nearest_edge(FULL, 960, 1070), Edge::Bottom);
        assert_eq!(nearest_edge(FULL, 10, 540), Edge::Left);
        assert_eq!(nearest_edge(FULL, 1910, 540), Edge::Right);
        assert_eq!(nearest_edge(FULL, -50, 540), Edge::Left);
    }

    #[test]
    fn edge_parse_roundtrip() {
        for e in [Edge::Top, Edge::Right, Edge::Bottom, Edge::Left] {
            assert_eq!(Edge::parse(e.as_str()), Some(e));
        }
        assert_eq!(Edge::parse("tengah"), None);
        assert!(Edge::Left.is_vertical() && !Edge::Top.is_vertical());
    }

    #[test]
    fn nearest_area_picks_containing_then_closest() {
        let right = Area { x: 1920, y: 0, w: 1920, h: 1080, scale: 1.0 };
        let all = [FULL, right];
        assert_eq!(nearest_area(&all, 100, 100), Some(FULL));
        assert_eq!(nearest_area(&all, 2000, 100), Some(right));
        assert_eq!(nearest_area(&all, 1919, 2000), Some(FULL)); // di luar bawah: terdekat
        assert_eq!(nearest_area(&[], 0, 0), None);
    }

    #[test]
    fn easing_endpoints() {
        assert_eq!(ease_out_cubic(0.0), 0.0);
        assert_eq!(ease_out_cubic(1.0), 1.0);
        assert!(ease_out_cubic(0.5) > 0.5);
    }
}
