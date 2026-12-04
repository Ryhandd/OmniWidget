//! Volume master sistem (perangkat output default). Di Windows memakai Core Audio
//! `IAudioEndpointVolume`, sama seperti slider volume di taskbar.

#[cfg(windows)]
mod win;
#[cfg(not(windows))]
mod other;

#[cfg(windows)]
use win as imp;
#[cfg(not(windows))]
use other as imp;

use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
pub struct VolumeState {
    /// 0–100.
    pub level: u8,
    pub muted: bool,
}

/// Volume sekarang, atau `None` bila tidak ada perangkat output.
#[tauri::command]
pub async fn system_volume_get() -> Result<Option<VolumeState>, String> {
    tokio::task::spawn_blocking(imp::get).await.map_err(|e| e.to_string())?
}

/// Set volume master (0–100). Menaikkan volume dari 0 sekaligus membuka mute, seperti Windows.
#[tauri::command]
pub async fn system_volume_set(level: u8) -> Result<VolumeState, String> {
    tokio::task::spawn_blocking(move || imp::set(level.min(100))).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn system_volume_mute(muted: bool) -> Result<VolumeState, String> {
    tokio::task::spawn_blocking(move || imp::mute(muted)).await.map_err(|e| e.to_string())?
}
