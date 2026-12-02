//! Konversi audio tanpa biner eksternal: dekode dengan `symphonia`, tulis ulang dengan encoder
//! murni Rust (`mp3lame-encoder`, `flacenc`, `vorbis_rs`, `hound`).
//!
//! Semua hasil dinormalisasi agar laju sampelnya didukung oleh encoder target. Seluruh pekerjaan
//! berjalan di thread blocking pemanggil (`spawn_blocking`), jadi tidak ada runtime async di sini.

use super::{error::ConvError, formats::Format, CancelToken};
use std::{
    borrow::Cow,
    fs::File,
    io::ErrorKind,
    num::{NonZeroU32, NonZeroU8},
    path::Path,
    sync::atomic::Ordering,
};
use symphonia::{
    core::{
        audio::SampleBuffer,
        codecs::{DecoderOptions, CODEC_TYPE_NULL},
        errors::Error as SymError,
        formats::FormatOptions,
        io::MediaSourceStream,
        meta::MetadataOptions,
        probe::Hint,
    },
    default::{get_codecs, get_probe},
};

/// Laju sampel yang didukung LAME (dan aman untuk semua encoder lain).
const SUPPORTED_RATES: [u32; 9] = [8000, 11025, 12000, 16000, 22050, 24000, 32000, 44100, 48000];
/// Seluruh audio didekode ke RAM (f32): batasi byte sampel (frame × kanal × 4), bukan durasi saja.
const MAX_PCM_BYTES: u64 = 1536 * 1024 * 1024;
/// Interval cek pembatalan saat resample/encode (dalam frame).
const CANCEL_STEP: usize = 1 << 16;

fn check(cancel: &CancelToken) -> Result<(), ConvError> {
    if cancel.load(Ordering::Relaxed) {
        Err(ConvError::Cancelled)
    } else {
        Ok(())
    }
}

/// Apakah `frames` × `channels` sampel f32 melebihi anggaran memori.
fn over_budget(frames: u64, channels: usize) -> bool {
    frames.saturating_mul(channels.max(1) as u64).saturating_mul(4) > MAX_PCM_BYTES
}

/// Pesan galat dengan batas menit untuk laju/kanal sebenarnya (bila diketahui).
fn too_big(rate: u32, channels: usize) -> ConvError {
    if rate == 0 || channels == 0 {
        return ConvError::Audio("Audio terlalu besar untuk dikonversi".into());
    }
    let minutes = MAX_PCM_BYTES / (channels as u64 * 4) / rate as u64 / 60;
    ConvError::Audio(format!(
        "Audio terlalu besar untuk dikonversi (maks ±{minutes} menit untuk {channels} kanal {rate} Hz)"
    ))
}

#[derive(Default)]
struct Pcm {
    channels: usize,
    sample_rate: u32,
    /// Satu vektor per kanal (planar), nilai ternormalisasi -1.0..=1.0.
    data: Vec<Vec<f32>>,
}

impl Pcm {
    fn frames(&self) -> usize {
        self.data.first().map_or(0, Vec::len)
    }
}

pub fn convert(
    input: &Path,
    output: &Path,
    to: Format,
    cancel: &CancelToken,
    progress: &dyn Fn(f32),
) -> Result<(), ConvError> {
    progress(0.02);
    let mut pcm = decode(input, cancel)?;
    if pcm.frames() == 0 {
        return Err(ConvError::Audio("Berkas audio tidak berisi sampel".into()));
    }
    progress(0.55);

    let target_rate = normalize_rate(pcm.sample_rate);
    resample(&mut pcm, target_rate, cancel)?;
    progress(0.65);

    match to {
        Format::Wav => write_wav(&pcm, output, cancel)?,
        Format::Mp3 => write_bytes(&pcm, output, cancel, encode_mp3)?,
        Format::Flac => write_bytes(&pcm, output, cancel, encode_flac)?,
        Format::Ogg => write_bytes(&pcm, output, cancel, encode_vorbis)?,
        _ => return Err(ConvError::NoRoute),
    }
    progress(1.0);
    Ok(())
}

// ---------- Dekode ----------

fn decode(input: &Path, cancel: &CancelToken) -> Result<Pcm, ConvError> {
    let file = File::open(input)?;
    let stream = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = input.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let probed = get_probe()
        .format(
            &hint,
            stream,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| ConvError::Audio(format!("Tidak bisa membaca berkas audio: {e}")))?;
    let mut format = probed.format;

    let track = format
        .default_track()
        .filter(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or_else(|| ConvError::Audio("Berkas ini tidak memiliki trek audio yang didukung".into()))?;
    let track_id = track.id;
    // Tolak lebih awal bila panjang diketahui dari header.
    if let Some(n) = track.codec_params.n_frames {
        let ch = track.codec_params.channels.map_or(1, |c| c.count());
        if over_budget(n, ch) {
            return Err(too_big(track.codec_params.sample_rate.unwrap_or(0), ch));
        }
    }
    let mut decoder = get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| ConvError::Audio(format!("Kodek audio tidak didukung: {e}")))?;

    let mut pcm = Pcm::default();

    loop {
        check(cancel)?;
        if over_budget(pcm.frames() as u64, pcm.channels) {
            return Err(too_big(pcm.sample_rate, pcm.channels));
        }
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(SymError::IoError(e)) if e.kind() == ErrorKind::UnexpectedEof => break,
            Err(SymError::ResetRequired) => break,
            Err(SymError::IoError(e)) => return Err(ConvError::Io(e)),
            Err(e) => return Err(ConvError::Audio(format!("Gagal membaca paket audio: {e}"))),
        };
        if packet.track_id() != track_id {
            continue;
        }

        let decoded = match decoder.decode(&packet) {
            Ok(d) => d,
            // Satu paket rusak tidak membatalkan seluruh konversi.
            Err(SymError::DecodeError(_)) => continue,
            Err(e) => return Err(ConvError::Audio(format!("Gagal mendekode audio: {e}"))),
        };

        let spec = *decoded.spec();
        let channels = spec.channels.count();
        if channels == 0 {
            continue;
        }
        if pcm.channels == 0 {
            pcm.channels = channels;
            pcm.sample_rate = spec.rate;
            pcm.data = vec![Vec::new(); channels];
        }

        // Buffer baru per paket: kapasitas paket bisa berubah, dan `copy_interleaved_ref`
        // membutuhkan buffer yang cukup.
        let mut buf = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
        buf.copy_interleaved_ref(decoded);

        if channels == pcm.channels {
            for frame in buf.samples().chunks_exact(channels) {
                for (c, sample) in frame.iter().enumerate() {
                    pcm.data[c].push(*sample);
                }
            }
        }
    }

    Ok(pcm)
}

// ---------- Resampling ----------

fn normalize_rate(rate: u32) -> u32 {
    if SUPPORTED_RATES.contains(&rate) {
        return rate;
    }
    // Laju eksotis (mis. 96000) diturunkan ke 44100 agar kompatibel dengan semua encoder.
    44100
}

/// Interpolasi linear sederhana. Cukup untuk konversi umum, tanpa dependensi tambahan.
fn resample(pcm: &mut Pcm, target: u32, cancel: &CancelToken) -> Result<(), ConvError> {
    if pcm.sample_rate == target || pcm.frames() == 0 {
        pcm.sample_rate = target;
        return Ok(());
    }
    let in_len = pcm.frames();
    if in_len < 2 {
        pcm.sample_rate = target;
        return Ok(());
    }
    let ratio = pcm.sample_rate as f64 / target as f64;
    let out_len = ((in_len as f64) / ratio).round().max(1.0) as usize;

    for channel in pcm.data.iter_mut() {
        let mut out = Vec::with_capacity(out_len);
        for i in 0..out_len {
            if i % CANCEL_STEP == 0 {
                check(cancel)?;
            }
            let pos = i as f64 * ratio;
            let i0 = (pos.floor() as usize).min(in_len - 1);
            let i1 = (i0 + 1).min(in_len - 1);
            let frac = (pos - i0 as f64) as f32;
            out.push(channel[i0] * (1.0 - frac) + channel[i1] * frac);
        }
        *channel = out;
    }
    pcm.sample_rate = target;
    Ok(())
}

// ---------- Encoder ----------

fn write_bytes(
    pcm: &Pcm,
    output: &Path,
    cancel: &CancelToken,
    encode: fn(&Pcm, &CancelToken) -> Result<Vec<u8>, ConvError>,
) -> Result<(), ConvError> {
    let bytes = encode(pcm, cancel)?;
    std::fs::write(output, bytes)?;
    Ok(())
}

fn to_i16(sample: f32) -> i16 {
    (sample.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16
}

type Mp3Channels<'a> = (Option<Cow<'a, [f32]>>, Option<&'a [f32]>, Option<&'a [f32]>);

/// LAME hanya mendukung mono/stereo. Kanal > 2 dirata-ratakan menjadi satu kanal.
/// Mono/stereo dipinjam langsung (tanpa salinan).
fn mp3_channels(pcm: &Pcm) -> Result<Mp3Channels<'_>, ConvError> {
    match pcm.channels {
        1 => Ok((Some(Cow::Borrowed(&pcm.data[0][..])), None, None)),
        2 => Ok((None, Some(&pcm.data[0][..]), Some(&pcm.data[1][..]))),
        n if n > 2 => {
            let mut mono = vec![0.0f32; pcm.frames()];
            for channel in &pcm.data {
                for (dst, src) in mono.iter_mut().zip(channel.iter()) {
                    *dst += *src / n as f32;
                }
            }
            Ok((Some(Cow::Owned(mono)), None, None))
        }
        _ => Err(ConvError::Audio("Tidak ada kanal audio".into())),
    }
}

fn encode_mp3(pcm: &Pcm, cancel: &CancelToken) -> Result<Vec<u8>, ConvError> {
    use mp3lame_encoder::{Builder, Bitrate, DualPcm, FlushNoGap, MonoPcm, Quality};

    let (mono, left, right) = mp3_channels(pcm)?;
    let channels = if mono.is_some() { 1u8 } else { 2u8 };

    let mut encoder = Builder::new()
        .ok_or_else(|| ConvError::Audio("Encoder MP3 tidak tersedia".into()))?
        .with_num_channels(channels)
        .and_then(|b| b.with_sample_rate(pcm.sample_rate))
        .and_then(|b| b.with_brate(Bitrate::Kbps192))
        .and_then(|b| b.with_quality(Quality::Best))
        .and_then(Builder::build)
        .map_err(|e| ConvError::Audio(format!("Pengaturan encoder MP3 tidak valid: {e}")))?;

    let mut out = Vec::new();

    // LAME menulis ke *spare capacity* Vec, jadi kapasitas harus disediakan sebelum setiap
    // pemanggilan. Ukuran aman menurut dokumentasi LAME: 1,25 * jumlah sampel + 7200.
    const CHUNK: usize = 1152 * 16;
    fn reserve_for(out: &mut Vec<u8>, samples: usize) {
        out.reserve(samples * 5 / 4 + 7200);
    }

    match (mono, left, right) {
        (Some(mono), _, _) => {
            for chunk in mono.chunks(CHUNK) {
                check(cancel)?;
                reserve_for(&mut out, chunk.len());
                encoder
                    .encode_to_vec(MonoPcm(chunk), &mut out)
                    .map_err(|e| ConvError::Audio(format!("Gagal mengodekan MP3: {e}")))?;
            }
        }
        (_, Some(left), Some(right)) => {
            for (l, r) in left.chunks(CHUNK).zip(right.chunks(CHUNK)) {
                check(cancel)?;
                reserve_for(&mut out, l.len());
                encoder
                    .encode_to_vec(DualPcm { left: l, right: r }, &mut out)
                    .map_err(|e| ConvError::Audio(format!("Gagal mengodekan MP3: {e}")))?;
            }
        }
        _ => return Err(ConvError::Audio("Tidak ada kanal audio".into())),
    }

    reserve_for(&mut out, 0);
    encoder
        .flush_to_vec::<FlushNoGap>(&mut out)
        .map_err(|e| ConvError::Audio(format!("Gagal menutup MP3: {e}")))?;
    Ok(out)
}

/// Sumber FLAC yang meng-interleave per blok dari data planar, tanpa salinan penuh di RAM.
struct PcmSource<'a> {
    pcm: &'a Pcm,
    pos: usize,
    buf: Vec<i32>,
    cancel: &'a CancelToken,
}

impl flacenc::source::Source for PcmSource<'_> {
    fn channels(&self) -> usize {
        self.pcm.channels
    }
    fn bits_per_sample(&self) -> usize {
        16
    }
    fn sample_rate(&self) -> usize {
        self.pcm.sample_rate as usize
    }
    fn read_samples<F: flacenc::source::Fill>(
        &mut self,
        block_size: usize,
        dest: &mut F,
    ) -> Result<usize, flacenc::error::SourceError> {
        // Dibatalkan: akhiri aliran; pemanggil memeriksa token setelahnya.
        if self.cancel.load(Ordering::Relaxed) {
            return Ok(0);
        }
        let end = (self.pos + block_size).min(self.pcm.frames());
        self.buf.clear();
        for frame in self.pos..end {
            for channel in &self.pcm.data {
                self.buf.push(to_i16(channel[frame]) as i32);
            }
        }
        dest.fill_interleaved(&self.buf)?;
        let n = end - self.pos;
        self.pos = end;
        Ok(n)
    }
    fn len_hint(&self) -> Option<usize> {
        Some(self.pcm.frames())
    }
}

fn encode_flac(pcm: &Pcm, cancel: &CancelToken) -> Result<Vec<u8>, ConvError> {
    use flacenc::{component::BitRepr, error::Verify};

    check(cancel)?;
    let config = flacenc::config::Encoder::default()
        .into_verified()
        .map_err(|_| ConvError::Audio("Pengaturan encoder FLAC tidak valid".into()))?;
    let source = PcmSource { pcm, pos: 0, buf: Vec::new(), cancel };
    let stream = flacenc::encode_with_fixed_block_size(&config, source, config.block_size)
        .map_err(|e| ConvError::Audio(format!("Gagal mengodekan FLAC: {e}")))?;
    check(cancel)?;

    let mut sink = flacenc::bitsink::ByteSink::new();
    stream
        .write(&mut sink)
        .map_err(|e| ConvError::Audio(format!("Gagal menulis FLAC: {e}")))?;
    Ok(sink.into_inner())
}

fn encode_vorbis(pcm: &Pcm, cancel: &CancelToken) -> Result<Vec<u8>, ConvError> {
    use vorbis_rs::VorbisEncoderBuilder;
    let mut sink = Vec::new();
    {
        let rate = NonZeroU32::new(pcm.sample_rate)
            .ok_or_else(|| ConvError::Audio("Laju sampel tidak valid".into()))?;
        let channels = NonZeroU8::new(pcm.channels as u8)
            .ok_or_else(|| ConvError::Audio("Jumlah kanal tidak valid".into()))?;
        let mut encoder = VorbisEncoderBuilder::new(rate, channels, &mut sink)
            .map_err(|e| ConvError::Audio(format!("Gagal membuat encoder OGG: {e}")))?
            .build()
            .map_err(|e| ConvError::Audio(format!("Gagal membuat encoder OGG: {e}")))?;
        // Per potongan agar pembatalan terasa cepat.
        let mut start = 0;
        while start < pcm.frames() {
            check(cancel)?;
            let end = (start + CANCEL_STEP).min(pcm.frames());
            let block: Vec<&[f32]> = pcm.data.iter().map(|c| &c[start..end]).collect();
            encoder
                .encode_audio_block(&block)
                .map_err(|e| ConvError::Audio(format!("Gagal mengodekan OGG: {e}")))?;
            start = end;
        }
        encoder
            .finish()
            .map_err(|e| ConvError::Audio(format!("Gagal menutup OGG: {e}")))?;
    }
    Ok(sink)
}

fn write_wav(pcm: &Pcm, output: &Path, cancel: &CancelToken) -> Result<(), ConvError> {
    let spec = hound::WavSpec {
        channels: pcm.channels as u16,
        sample_rate: pcm.sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(output, spec)
        .map_err(|e| ConvError::Audio(format!("Gagal membuat WAV: {e}")))?;
    for frame in 0..pcm.frames() {
        if frame % CANCEL_STEP == 0 {
            check(cancel)?;
        }
        for channel in &pcm.data {
            writer
                .write_sample(to_i16(channel[frame]))
                .map_err(|e| ConvError::Audio(format!("Gagal menulis WAV: {e}")))?;
        }
    }
    writer
        .finalize()
        .map_err(|e| ConvError::Audio(format!("Gagal menutup WAV: {e}")))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nada sinus 0,1 detik mono 44,1 kHz: cukup panjang agar encoder mengeluarkan frame.
    fn nada() -> Pcm {
        let frames = 4410;
        let data = vec![(0..frames)
            .map(|i| (i as f32 * 0.05).sin() * 0.5)
            .collect::<Vec<f32>>()];
        Pcm {
            channels: 1,
            sample_rate: 44100,
            data,
        }
    }

    #[test]
    fn laju_eksotis_dinormalisasi() {
        assert_eq!(normalize_rate(96000), 44100);
        assert_eq!(normalize_rate(48000), 48000);
        assert_eq!(normalize_rate(8000), 8000);
    }

    #[test]
    fn resample_mengubah_panjang_sesuai_rasio() {
        let mut pcm = nada();
        resample(&mut pcm, 22050, &CancelToken::default()).unwrap();
        assert_eq!(pcm.sample_rate, 22050);
        let frame = pcm.frames() as i64;
        assert!((frame - 2205).abs() <= 2, "frames={frame}");
    }

    #[test]
    fn semua_encoder_menghasilkan_berkas_dengan_magic_benar() {
        let pcm = nada();
        let c = CancelToken::default();

        let mp3 = encode_mp3(&pcm, &c).expect("MP3");
        assert!(mp3.len() > 100, "mp3 terlalu pendek: {}", mp3.len());
        // Setiap frame MPEG diawali sync word 11 bit.
        assert!(mp3.windows(2).any(|w| w[0] == 0xFF && (w[1] & 0xE0) == 0xE0));

        let flac = encode_flac(&pcm, &c).expect("FLAC");
        assert_eq!(&flac[..4], b"fLaC");

        let ogg = encode_vorbis(&pcm, &c).expect("OGG");
        assert_eq!(&ogg[..4], b"OggS");

        let dir = tempfile::tempdir().unwrap();
        let wav_path = dir.path().join("nada.wav");
        write_wav(&pcm, &wav_path, &c).expect("WAV");
        let wav = std::fs::read(&wav_path).unwrap();
        assert_eq!(&wav[..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
    }

    #[test]
    fn kanal_lebih_dari_dua_diturunkan_ke_mono_untuk_mp3() {
        let mut pcm = nada();
        pcm.channels = 4;
        pcm.data = vec![pcm.data[0].clone(); 4];
        let (mono, left, right) = mp3_channels(&pcm).unwrap();
        assert!(mono.is_some() && left.is_none() && right.is_none());
        assert_eq!(mono.unwrap().len(), pcm.frames());
    }

    #[test]
    fn encode_berhenti_saat_dibatalkan() {
        let pcm = nada();
        let c = CancelToken::default();
        c.store(true, Ordering::SeqCst);
        assert!(matches!(encode_mp3(&pcm, &c), Err(ConvError::Cancelled)));
        assert!(matches!(encode_vorbis(&pcm, &c), Err(ConvError::Cancelled)));
        assert!(matches!(encode_flac(&pcm, &c), Err(ConvError::Cancelled)));
    }

    #[test]
    fn anggaran_memori_memperhitungkan_kanal() {
        let max_mono = MAX_PCM_BYTES / 4;
        assert!(!over_budget(max_mono, 1));
        assert!(over_budget(max_mono, 2), "stereo memakai dua kali memori");
        assert!(over_budget(u64::MAX, 8), "tidak overflow");
        let ConvError::Audio(msg) = too_big(48000, 2) else { panic!() };
        assert!(msg.contains("69 menit"), "{msg}");
    }
}
