//! Volume master lewat Core Audio: perangkat render default -> `IAudioEndpointVolume`.

use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
};

use super::VolumeState;

fn err<E: std::fmt::Display>(e: E) -> String {
    format!("Volume: {e}")
}

/// Seimbangkan CoInitializeEx/CoUninitialize (thread pool tokio bisa sudah punya apartment).
struct Com(bool);

impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

fn com() -> Com {
    Com(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok())
}

/// `None` = tidak ada perangkat output aktif (mis. semua speaker dicabut).
fn endpoint() -> Result<Option<IAudioEndpointVolume>, String> {
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(err)?;
        let Ok(device) = enumerator.GetDefaultAudioEndpoint(eRender, eConsole) else {
            return Ok(None);
        };
        device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None).map(Some).map_err(err)
    }
}

fn read(v: &IAudioEndpointVolume) -> Result<VolumeState, String> {
    unsafe {
        let level = v.GetMasterVolumeLevelScalar().map_err(err)?;
        let muted = v.GetMute().map_err(err)?.as_bool();
        Ok(VolumeState { level: (level.clamp(0.0, 1.0) * 100.0).round() as u8, muted })
    }
}

const NO_DEVICE: &str = "Tidak ada perangkat audio output yang aktif";

pub fn get() -> Result<Option<VolumeState>, String> {
    let _com = com();
    match endpoint()? {
        Some(v) => read(&v).map(Some),
        None => Ok(None),
    }
}

pub fn set(level: u8) -> Result<VolumeState, String> {
    let _com = com();
    let v = endpoint()?.ok_or(NO_DEVICE)?;
    unsafe {
        v.SetMasterVolumeLevelScalar(level as f32 / 100.0, std::ptr::null()).map_err(err)?;
        if level > 0 && v.GetMute().map_err(err)?.as_bool() {
            v.SetMute(false, std::ptr::null()).map_err(err)?;
        }
    }
    read(&v)
}

pub fn mute(muted: bool) -> Result<VolumeState, String> {
    let _com = com();
    let v = endpoint()?.ok_or(NO_DEVICE)?;
    unsafe { v.SetMute(muted, std::ptr::null()).map_err(err)? };
    read(&v)
}
