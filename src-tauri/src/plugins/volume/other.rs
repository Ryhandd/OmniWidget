//! Volume sistem baru diimplementasikan di Windows.

use super::VolumeState;

pub fn get() -> Result<Option<VolumeState>, String> {
    Ok(None)
}

pub fn set(_level: u8) -> Result<VolumeState, String> {
    Err("Pengaturan volume sistem baru tersedia di Windows".into())
}

pub fn mute(_muted: bool) -> Result<VolumeState, String> {
    Err("Pengaturan volume sistem baru tersedia di Windows".into())
}
