# Panduan kontribusi SolderLink

[← README proyek](README.md) · [📚 Dokumentasi](docs/README.md)

[🐛 Laporan masalah](#laporkan-masalah) · [🔀 Pull request](#ajukan-pull-request) · [🧪 Berkas pengujian](#simpan-berkas-pengujian)

## Laporkan masalah

1. Cari laporan serupa di [GitHub Issues](https://github.com/baaaaan1/SolderLink/issues).
2. Jika belum ada, buka [formulir laporan masalah](https://github.com/baaaaan1/SolderLink/issues/new/choose). Gunakan judul yang menyebut bagian aplikasi dan gejalanya, misalnya **Monitor tetap kosong setelah kabel USB dipasang ulang**.
3. Tulis langkah untuk mengulang masalah, hasil yang muncul, dan hasil yang diharapkan. Cantumkan versi Windows dan SolderLink. Versi aplikasi tersedia di **Bantuan → Tentang** atau **Help → About**.

| Jika masalah terjadi pada | Sertakan |
| --- | --- |
| 🔌 **Live USB** | Model stasiun, port COM, kondisi **USB Monitoring**, pesan **Diagnostics**, dan [versi firmware](docs/penggunaan.md#lihat-versi-firmware-stasiun) jika tersedia. |
| 🔄 **Pembaruan firmware** | Mode pemasangan, tahap terakhir yang tampil, dan pesan kesalahan. |
| 🖥️ **Tampilan atau mode dev** | Ukuran jendela, skala DPI, perintah yang dijalankan, dan tangkapan layar jika relevan. |

> [!IMPORTANT]
> Samarkan nomor seri perangkat dan data pribadi sebelum mengunggah log atau tangkapan layar.

## Ajukan pull request

1. **Siapkan branch.** Buat branch kerja dari `main` di repositori utama jika memiliki akses tulis, atau di fork Anda. [Panduan mulai cepat](README.md#mulai-cepat)
2. **Buat perubahan.** Fokuskan setiap pull request pada satu masalah. Perbarui panduan jika langkah pengguna berubah. [Indeks dokumentasi](docs/README.md)
3. **Periksa hasil.** Jalankan pemeriksaan yang sesuai dengan perubahan Anda. Untuk pengujian perangkat, catat hasil uji fisik dan skenario yang belum diuji. [Panduan pengujian](docs/pengujian.md)
4. **Buka pull request ke `main`.** Jelaskan dampak perubahan dan sertakan hasil pemeriksaan. Jika perubahan menyelesaikan issue, tulis `Closes #123` dengan nomor issue yang sesuai. [Templat pull request](.github/pull_request_template.md)

| Perubahan | Pemeriksaan |
| --- | --- |
| Antarmuka | `npm run check` dari akar repositori. |
| Identitas firmware | `node --experimental-strip-types --test tests/firmware-identity.test.mjs` dari akar repositori. |
| Rust | `cargo fmt --check` dan `cargo test --locked` dari `src-tauri/`. |
| Dokumentasi | Periksa tautan, judul bagian, dan contoh perintah. |

## Simpan berkas pengujian

- Simpan rekaman USB mentah di `captures/` untuk pekerjaan lokal. [Aturan Git](.gitignore)
- Letakkan cuplikan yang dipakai dalam tes di `src-tauri/tests/fixtures/`. Catat asal, versi firmware jika diketahui, dan skenario yang dicakup. [Daftar cuplikan telemetri](docs/pengujian.md#fixture-telemetri)
