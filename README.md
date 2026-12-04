<div align="center">

<img src="src-tauri/icons/128x128@2x.png" alt="Logo OmniWidget" width="112" />

# OmniWidget

**Widget desktop modular bergaya Dynamic Island untuk Windows.**
Satu pulau kecil di atas layar yang menyimpan alat-alat harian Anda: to-do, pomodoro, riwayat clipboard, konverter berkas, kontrol musik, dan banyak lagi.

[![Rilis terbaru](https://img.shields.io/github/v/release/Ryhandd/OmniWidget?label=rilis&sort=semver)](https://github.com/Ryhandd/OmniWidget/releases/latest)
[![Build Windows](https://github.com/Ryhandd/OmniWidget/actions/workflows/build-windows.yml/badge.svg)](https://github.com/Ryhandd/OmniWidget/actions/workflows/build-windows.yml)
![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6)
![Dibangun dengan Tauri](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white)

[**⬇ Unduh OmniWidget**](https://github.com/Ryhandd/OmniWidget/releases/latest)

</div>

---

## Kenapa OmniWidget?

- **Selalu siap, tidak menghalangi.** Widget tampil sebagai pulau ringkas di atas layar dan terbuka hanya saat dibutuhkan, lewat hotkey atau ikon tray.
- **Ringan.** Dibangun dengan Tauri dan Rust, bukan Electron. Setiap modul baru dimuat saat tab-nya pertama kali dibuka, dan mode **Deep Sleep** menidurkan widget sepenuhnya saat tidak dipakai.
- **Privat secara bawaan.** Semua data disimpan di komputer Anda sendiri. Riwayat clipboard dienkripsi, dan isi yang ditandai rahasia oleh pengelola kata sandi tidak pernah direkam.
- **Tanpa instalasi tambahan.** Konverter gambar, audio, dokumen, dan PDF berjalan langsung tanpa perlu memasang program lain.

## Fitur

| Modul | Kegunaan |
| --- | --- |
| ✦ **Anatomy Prompt** | Menyusun prompt AI yang terstruktur per blok (peran, konteks, tugas, format, dll.), lengkap dengan perkiraan jumlah token. Bisa membuat draf otomatis dengan penyedia AI pilihan Anda. |
| ☑ **To-do & Pengingat** | Daftar tugas dengan prioritas, tenggat, pengingat, dan tugas berulang. Tulis dengan bahasa sehari-hari, misalnya `Kirim laporan besok jam 9 !` atau `Minum obat tiap hari jam 7.30`. |
| ◷ **Pomodoro** | Timer fokus dengan sesi istirahat pendek dan panjang yang bisa diatur, plus notifikasi saat fase berganti. |
| ⧉ **Clipboard** | Riwayat teks dan gambar yang pernah disalin, dengan pencarian dan item yang bisa disematkan. Disimpan terenkripsi (ChaCha20‑Poly1305, kunci di Windows Credential Manager). |
| ⇄ **Converter** | Seret dan lepas berkas untuk mengonversi gambar (PNG, JPG, WEBP, BMP, GIF, ICO), audio (MP3, WAV, FLAC, OGG, M4A), dokumen (DOCX, Markdown, HTML, TXT), serta PDF ke gambar, teks, atau DOCX. |
| ♪ **Musik** | Menampilkan lagu yang sedang diputar beserta sampulnya dan tombol kontrol, untuk pemutar apa pun di Windows. Pilih sumbernya di **Pengaturan → Musik**: Spotify (akun Free cukup), YouTube Music di browser (gratis dengan iklan, tanpa Premium), atau **Online di widget**: lagu Audius dan ribuan radio internet diputar langsung tanpa membuka aplikasi/tab lain. |
| ☀ **Kecerahan** | Mengatur kecerahan monitor langsung dari widget, dengan preset cepat. |
| ◉ **Eyedropper & Penggaris** | Ambil warna dari mana saja di layar (HEX, RGB, HSL, HSV, CSS) dan ukur jarak dalam piksel. |
| ▦ **QR Code** | Buat kode QR untuk teks, tautan, atau kredensial Wi‑Fi, lalu simpan sebagai PNG atau SVG. |
| ∿ **Monitor Sistem** | Grafik penggunaan CPU dan memori secara langsung, serta daftar aplikasi yang paling boros memori dan bisa ditutup langsung. |
| ⚙ **Pengaturan** | Tema, autostart, dan konfigurasi penyedia AI. |

**Tema:** Midnight (bawaan), Glass Dark, Retro, dan Neo‑Brutalism.

## Instalasi

1. Buka halaman [**Releases**](https://github.com/Ryhandd/OmniWidget/releases/latest).
2. Unduh berkas `OmniWidget_x.y.z_x64_en-US.msi`.
3. Jalankan installer dan ikuti langkahnya.

**Persyaratan:** Windows 10 atau 11 (64‑bit). Microsoft Edge WebView2 diperlukan; sudah tersedia di hampir semua Windows 10/11 dan akan diunduh otomatis oleh installer bila belum ada.

> [!NOTE]
> Installer belum ditandatangani secara digital, sehingga Windows SmartScreen mungkin menampilkan peringatan.
> Klik **More info → Run anyway** untuk melanjutkan.

## Cara Pakai

| Aksi | Cara |
| --- | --- |
| Buka / tutup widget | `Ctrl + Alt + Space` |
| Hotkey cadangan | `Ctrl + Alt + W`, lalu `Ctrl + Shift + Alt + Space` (dipakai otomatis bila kombinasi utama sudah dipakai aplikasi lain) |
| Lewat tray | Klik kiri ikon OmniWidget di system tray |
| Menu tray | Klik kanan: **Tampilkan**, **Reset posisi**, **Deep Sleep**, **Keluar** |

- Seret pulau untuk memindahkannya ke posisi mana pun di layar. Gunakan **Reset posisi** di tray bila widget hilang dari layar.
- Autostart mati secara bawaan. Nyalakan di **Pengaturan → Startup** agar OmniWidget berjalan saat Windows menyala.

### Menghubungkan AI (opsional)

Fitur AI di Anatomy Prompt bekerja dengan penyedia yang Anda pilih sendiri di **Pengaturan → AI**:

- **Kompatibel OpenAI:** OpenAI, OpenRouter, Groq, Gemini (endpoint kompatibel), dan lainnya.
- **Anthropic:** Claude melalui Messages API.
- **Lokal:** Ollama atau LM Studio di `localhost`, tanpa API key.

## Privasi

OmniWidget tidak mengirim data apa pun ke server pengembang. Koneksi keluar hanya terjadi untuk fitur yang Anda aktifkan sendiri, yaitu penyedia AI yang Anda konfigurasikan, akun Spotify yang Anda hubungkan, serta Audius dan radio-browser.info saat Anda memakai pemutar online. Riwayat clipboard disimpan terenkripsi di perangkat, dan konten yang ditandai sensitif (misalnya dari pengelola kata sandi) dilewati.

## Pemecahan Masalah

- **Hotkey tidak berfungsi.** Kombinasi tersebut kemungkinan sudah dipakai aplikasi lain. Coba hotkey cadangan di atas, atau buka widget dari ikon tray.
- **Aplikasi tidak muncul.** Periksa berkas log `omniwidget.log` di folder data aplikasi (`%LOCALAPPDATA%\com.omniwidget.app`) dan sertakan isinya saat melaporkan masalah.
- **Konversi DOCX → PDF kurang rapi.** Pasang LibreOffice (opsional); OmniWidget akan memakainya otomatis untuk tata letak yang lebih akurat.

Menemukan bug atau punya ide fitur? Silakan buka [Issue](https://github.com/Ryhandd/OmniWidget/issues).

## Untuk Pengembang

<details>
<summary><b>Build dari source</b></summary>

Kebutuhan: [Node.js 20+](https://nodejs.org), [Rust](https://rustup.rs) (toolchain MSVC), dan Visual Studio Build Tools dengan workload *Desktop development with C++*.

```bash
npm install
npm run dev     # mode pengembangan dengan hot reload
npm run build   # membuat installer di src-tauri/target/release/bundle/
npm run test:web
```

Panduan lebih lengkap ada di [BUILD.md](BUILD.md).

</details>

<details>
<summary><b>Membuat rilis baru</b></summary>

Rilis dibangun otomatis oleh GitHub Actions. Cukup buat tag versi lalu push:

```bash
git tag v1.0.1
git push origin v1.0.1
```

Workflow **Build Windows** akan membangun installer MSI dengan versi dari tag, membuat halaman Release, dan mengunggah installer beserta catatan rilis otomatis. Tag berformat `vX.Y.Z-N` (misalnya `v1.1.0-1`) ditandai sebagai pre-release.

</details>

<details>
<summary><b>Teknologi</b></summary>

- **Shell aplikasi:** [Tauri 2](https://tauri.app) dan Rust
- **Antarmuka:** [Preact](https://preactjs.com), TypeScript, Vite, Tailwind CSS
- **Penyimpanan:** SQLite lokal; kunci enkripsi clipboard di keychain OS
- **PDF:** Pdfium (dipaketkan bersama installer)

</details>

---

<div align="center">
<sub>Dibuat dengan ❤ oleh <a href="https://github.com/Ryhandd">Ryhandd</a></sub>
</div>
