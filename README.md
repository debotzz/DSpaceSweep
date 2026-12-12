<div align="center">

<img src="SpaceSweep.ico" width="96" alt="Ikon DSpaceSweep">

# DSpaceSweep

**Temukan folder dan file yang memenuhi disk Anda, lalu bersihkan dengan aman.**

![Versi](https://img.shields.io/badge/versi-1.1.0-2563eb)
![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078d4)
![Rust](https://img.shields.io/badge/dibuat%20dengan-Rust-b7410e)

<img src="docs/screenshot.png" width="900" alt="Tampilan DSpaceSweep">

</div>

## Tentang

DSpaceSweep adalah aplikasi desktop untuk memindai ukuran folder dan file. Hasilnya diurutkan dari yang terbesar, bisa disaring, dan item yang tidak diperlukan dikirim ke Recycle Bin.

## Fitur

- 📊 Memindai ukuran folder dan file beserta isinya
- 🔎 Filter tipe, ukuran minimum, ekstensi, dan pencarian nama atau lokasi
- 🎬 Tombol cepat untuk file video dan arsip/ISO
- ↕️ Urutkan menurut nama, tipe, atau ukuran
- 🖱️ Klik kanan untuk membuka folder atau mengirim ke Recycle Bin
- 🗑️ Konfirmasi sebelum menghapus, tidak langsung hapus permanen
- 🛡️ Panduan jika diblokir Controlled Folder Access

## Unduh dan jalankan

1. Buka halaman [Releases](../../releases) dan unduh `dspacesweep.exe`.
2. Klik dua kali, lalu setujui permintaan izin administrator (UAC).
3. Klik **Pilih Folder**, lalu **Mulai Scan**.

> **Catatan:** aplikasi ini belum ditandatangani secara digital, sehingga Windows SmartScreen mungkin menampilkan peringatan. Unduh hanya dari halaman Releases resmi ini.

### Muncul "akses ditolak"?

Windows bisa melindungi folder seperti *Documents* dan *Pictures*. Buka **Windows Security → Virus & threat protection → Manage ransomware protection → Allow an app through Controlled folder access**, lalu tambahkan `dspacesweep.exe`.

## Teknologi

| Komponen | Kegunaan |
|---|---|
| [Rust](https://www.rust-lang.org) | Bahasa pemrograman |
| [eframe / egui](https://github.com/emilk/egui) | Antarmuka aplikasi |
| [walkdir](https://crates.io/crates/walkdir) | Menelusuri folder |
| [trash](https://crates.io/crates/trash) | Mengirim item ke Recycle Bin |
| [rfd](https://crates.io/crates/rfd) | Dialog pilih folder |
| [image](https://crates.io/crates/image) | Memuat ikon |
| [winres](https://crates.io/crates/winres) | Ikon dan izin administrator pada `.exe` |

## Build dari source

```bash
cargo run              # untuk pengembangan
cargo build --release  # hasil: target/release/dspacesweep.exe
```

## Peringatan

Periksa kembali item yang dipilih sebelum menghapus, terutama folder sistem. Item yang dicentang tetap terpilih meskipun tersembunyi oleh filter.

---

<div align="center">Developed by <b>DEBOTZ</b></div>