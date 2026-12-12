<div align="center">

<img src="SpaceSweep.ico" width="96" alt="Ikon DSpaceSweep">

# DSpaceSweep

**Temukan folder dan file yang memenuhi disk Anda — lalu bersihkan dengan aman.**

[![Versi](https://img.shields.io/badge/versi-1.1.0-2563eb?style=flat-square)](../../releases)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078d4?style=flat-square)](#)
[![Rust](https://img.shields.io/badge/dibuat%20dengan-Rust-b7410e?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Lisensi](https://img.shields.io/badge/lisensi-MIT-16a34a?style=flat-square)](#)

<img src="docs/screenshot.png" width="900" alt="Tampilan DSpaceSweep">

</div>

---

## 📖 Daftar Isi

- [Tentang](#-tentang)
- [Fitur](#-fitur)
- [Unduh dan Jalankan](#-unduh-dan-jalankan)
- [Troubleshooting](#-troubleshooting)
- [Teknologi](#-teknologi)
- [Build dari Source](#-build-dari-source)
- [Peringatan](#-peringatan)

---

## ✨ Tentang

**DSpaceSweep** adalah aplikasi desktop ringan untuk memindai ukuran folder dan file di disk Anda. Hasil pemindaian diurutkan dari yang terbesar, bisa disaring berdasarkan tipe, ukuran, ekstensi, atau kata kunci — lalu item yang tidak diperlukan dapat dikirim ke **Recycle Bin** dengan aman.

Cocok untuk:
- 🧹 Membersihkan disk yang penuh
- 🔍 Menemukan file besar yang terlupakan
- 📦 Mengelola folder unduhan & arsip

---

## 🚀 Fitur

| Fitur | Deskripsi |
|---|---|
| 📊 **Pemindaian Mendalam** | Menghitung ukuran folder beserta seluruh isinya secara rekursif |
| 🔎 **Filter Fleksibel** | Saring berdasarkan tipe, ukuran minimum, ekstensi, dan pencarian nama/path |
| 🎬 **Preset Cepat** | Tombol sekali klik untuk filter file video dan arsip/ISO |
| ↕️ **Urutkan Cerdas** | Urutkan berdasarkan nama, tipe, atau ukuran (asc/desc) |
| 🖱️ **Interaksi Intuitif** | Klik untuk memilih, `Ctrl+Click` untuk multi-select |
| 🗑️ **Hapus Aman** | Konfirmasi sebelum menghapus — item dikirim ke Recycle Bin, bukan dihapus permanen |
| 🛡️ **Panduan Proteksi** | Solusi jika diblokir oleh Windows Controlled Folder Access |

---

## 📥 Unduh dan Jalankan

1. Buka halaman **[Releases](../../releases)** dan unduh `DSpaceSweep-1.1.0.exe`.
2. Klik dua kali file tersebut, lalu setujui permintaan izin administrator (UAC).
3. Klik **📂 Pilih Folder**, tentukan target, lalu klik **▶ Mulai Scan**.

> **⚠️ Catatan Keamanan**
> Aplikasi ini **belum ditandatangani secara digital**, sehingga Windows SmartScreen mungkin menampilkan peringatan. Unduh hanya dari halaman Releases resmi ini.

---

## 🛠️ Troubleshooting

### Muncul "Akses Ditolak"?

Windows dapat melindungi folder penting seperti *Documents*, *Pictures*, dan *Desktop*. Jika Anda menemui error ini:

1. Buka **Windows Security** → **Virus & threat protection**
2. Klik **Manage ransomware protection**
3. Pada bagian **Controlled folder access**, klik **Allow an app through Controlled folder access**
4. Tambahkan `DSpaceSweep-1.1.0.exe`

---

## 🧰 Teknologi

| Komponen | Kegunaan |
|---|---|
| [**Rust**](https://www.rust-lang.org) | Bahasa pemrograman utama |
| [**eframe / egui**](https://github.com/emilk/egui) | Framework GUI native |
| [**walkdir**](https://crates.io/crates/walkdir) | Traversal direktori yang efisien |
| [**trash**](https://crates.io/crates/trash) | Integrasi Recycle Bin lintas platform |
| [**rfd**](https://crates.io/crates/rfd) | Dialog pemilihan folder native |
| [**image**](https://crates.io/crates/image) | Dekoding ikon aplikasi |
| [**winres**](https://crates.io/crates/winres) | Embed ikon & metadata `.exe` |

---

## 🔨 Build dari Source

**Prasyarat:** [Rust toolchain](https://rustup.rs) (stable)

```bash
# Jalankan untuk pengembangan
cargo run

# Build release (optimized)
cargo build --release

# Hasil binary:
# target/release/dspacesweep.exe