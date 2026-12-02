//! Scheduler tunggal (TDD 4.3/4.4): SATU thread yang tidur sampai tenggat terdekat dari semua sumber
//! (reminder to-do, akhir fase Pomodoro). Perubahan data memanggil `poke()` untuk menghitung ulang.
//!
//! Tidur dibatasi `MAX_PARK` agar tenggat yang terlewat saat laptop sleep (jam monoton bisa berhenti)
//! tetap terdeteksi segera setelah resume: waktu dihitung ulang dari jam dinding (epoch).

use std::sync::{Arc, Mutex};
use std::thread::Thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Manager};

const MAX_PARK: Duration = Duration::from_secs(60);

pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

/// Sumber tenggat. `next_due` murah (biasanya satu query/field); `fire` dipanggil bila `next_due <= now`.
pub trait Timed: Send + Sync {
    fn next_due(&self, app: &AppHandle) -> Option<i64>;
    fn fire(&self, app: &AppHandle, now: i64);
}

pub struct Scheduler {
    sources: Mutex<Vec<Arc<dyn Timed>>>,
    thread: Mutex<Option<Thread>>,
}

impl Scheduler {
    pub fn new() -> Self {
        Self { sources: Mutex::new(Vec::new()), thread: Mutex::new(None) }
    }

    pub fn register(&self, s: Arc<dyn Timed>) {
        self.sources.lock().unwrap().push(s);
        self.poke();
    }

    /// Data berubah: bangunkan thread agar menghitung ulang tenggat terdekat.
    pub fn poke(&self) {
        if let Some(t) = self.thread.lock().unwrap().as_ref() {
            t.unpark();
        }
    }
}

/// Helper: `poke` dari mana saja yang memegang AppHandle.
pub fn poke(app: &AppHandle) {
    if let Some(s) = app.try_state::<Scheduler>() {
        s.poke();
    }
}

/// Tenggat masih lewat setelah `fire` (mis. DB gagal): beberapa putaran pertama langsung, lalu jeda
/// 1, 2, 4 ... maks 30 dtk agar thread tidak berputar 100% CPU.
fn spin_backoff(spins: u32) -> Option<Duration> {
    if spins <= 2 {
        return None;
    }
    Some(Duration::from_secs(1u64 << (spins - 3).min(5)).min(Duration::from_secs(30)))
}

/// Lama tidur sampai tenggat `due` (None = tidak ada), dibatasi `MAX_PARK`.
fn until(due: Option<i64>, now: i64) -> Duration {
    due.map_or(MAX_PARK, |d| Duration::from_millis((d - now).max(0) as u64).min(MAX_PARK))
}

pub fn start(app: &AppHandle) {
    let a = app.clone();
    let mut spins = 0u32;
    let handle = std::thread::Builder::new()
        .name("scheduler".into())
        .spawn(move || loop {
            let sources: Vec<Arc<dyn Timed>> = a.state::<Scheduler>().sources.lock().unwrap().clone();
            let now = now_ms();
            let mut fired = vec![false; sources.len()];
            for (i, s) in sources.iter().enumerate() {
                if s.next_due(&a).is_some_and(|due| due <= now) {
                    s.fire(&a, now);
                    fired[i] = true;
                }
            }
            // Setelah fire, sumber mungkin punya tenggat baru (sudah lewat = macet, atau di depan).
            let now2 = now_ms();
            let (mut stuck, mut fresh, mut next) = (false, false, None::<i64>);
            for (i, s) in sources.iter().enumerate() {
                match s.next_due(&a) {
                    // Baru jatuh tempo (belum dicoba putaran ini): jalankan segera, bukan macet.
                    Some(due) if due <= now2 && !fired[i] => fresh = true,
                    Some(due) if due <= now2 => stuck = true,
                    Some(due) => next = Some(next.map_or(due, |n| n.min(due))),
                    None => {}
                }
            }
            if fresh {
                continue;
            }
            if stuck {
                spins = spins.saturating_add(1);
                match spin_backoff(spins) {
                    None => continue,
                    Some(wait) => {
                        if spins == 3 {
                            eprintln!("[omniwidget] scheduler: tenggat tidak maju setelah fire, mencoba lagi dengan jeda");
                        }
                        // Jeda hanya untuk sumber yang macet: jangan melewatkan tenggat sumber lain.
                        std::thread::park_timeout(wait.min(until(next, now2)));
                        continue;
                    }
                }
            }
            spins = 0;
            std::thread::park_timeout(until(next, now2));
        })
        .expect("gagal menjalankan scheduler");
    *app.state::<Scheduler>().thread.lock().unwrap() = Some(handle.thread().clone());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backoff_saat_tenggat_tidak_maju() {
        assert_eq!(spin_backoff(1), None);
        assert_eq!(spin_backoff(2), None);
        assert_eq!(spin_backoff(3), Some(Duration::from_secs(1)));
        assert_eq!(spin_backoff(4), Some(Duration::from_secs(2)));
        assert_eq!(spin_backoff(100), Some(Duration::from_secs(30)));
        // Jeda dipotong oleh tenggat sumber lain.
        assert_eq!(spin_backoff(100).unwrap().min(until(Some(5_000), 3_000)), Duration::from_secs(2));
        assert_eq!(until(None, 0), MAX_PARK);
        assert_eq!(until(Some(10), 20), Duration::ZERO);
    }
}
