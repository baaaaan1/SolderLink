# Kompilasi dan rilis Windows

[← Indeks dokumentasi](README.md) · [Panduan pengujian](pengujian.md) · [Workflow rilis](../.github/workflows/release-windows.yml)

[Kompilasi lokal](#kompilasi-lokal) · [Penandatanganan](#siapkan-penandatanganan) · [Penerbitan](#terbitkan-rilis)

## Kompilasi lokal

Siapkan [prasyarat Windows](../README.md#prasyarat), lalu jalankan `npm ci` dari direktori proyek. Gunakan salah satu perintah berikut.

| Hasil | Perintah | Lokasi |
| --- | --- | --- |
| Installer NSIS | `npm run tauri build` | `src-tauri/target/release/bundle/nsis/` |
| Aplikasi debug dengan aset tertanam | `npm run tauri build -- --debug --no-bundle` | `src-tauri/target/debug/solderlink.exe` |

## Siapkan penandatanganan

Aplikasi mengambil `latest.json` dan installer dari GitHub Releases di repositori `baaaaan1/SolderLink`. Kedua aset tersebut perlu dapat diakses oleh aplikasi yang telah terpasang.

1. Gunakan kembali pasangan kunci updater T210 Link agar instalasi lama dapat memverifikasi pembaruan. Untuk instalasi proyek baru, buat pasangan kunci updater sekali. Simpan kunci privat dan kata sandinya di tempat aman. [Panduan updater Tauri](https://v2.tauri.app/plugin/updater/).

   ```powershell
   npm run tauri signer generate -- --write-keys "$env:USERPROFILE\.tauri\t210-link.key"
   ```

2. Di GitHub, buka **Settings → Secrets and variables → Actions**, lalu masukkan nilai berikut.

   | Jenis | Nama | Nilai |
   | --- | --- | --- |
   | Variable | `TAURI_UPDATER_PUBLIC_KEY` | Isi `t210-link.key.pub` |
   | Secret | `TAURI_SIGNING_PRIVATE_KEY` | Isi `t210-link.key` |
   | Secret | `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Kata sandi, jika kunci dilindungi kata sandi |

## Terbitkan rilis

1. Pilih versi yang belum pernah diterbitkan. Samakan versi aplikasi di `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, dan `src-tauri/tauri.conf.json`. Jalankan [pemeriksaan otomatis](pengujian.md#pemeriksaan-otomatis).
2. Buat tag `vX.Y.Z` yang cocok dengan versi aplikasi dan isi anotasinya dengan catatan rilis. Ambil nomor versi dari konfigurasi Tauri dan sesuaikan isi catatannya.

   ```powershell
   $versiRilis = (Get-Content -Raw src-tauri/tauri.conf.json | ConvertFrom-Json).version
   git tag -a "v$versiRilis" -m "Ringkasan perubahan rilis"
   if ($LASTEXITCODE -ne 0) { throw "Tag v$versiRilis gagal dibuat." }
   git push origin "refs/tags/v$versiRilis"
   ```

3. Tunggu workflow **Release Windows installer** selesai. Periksa draf di [GitHub Releases](https://github.com/baaaaan1/SolderLink/releases). Pastikan installer NSIS x64, tanda tangan `.sig`, dan `latest.json` tersedia, lalu publikasikan sebagai **Latest**.
4. Dari versi sebelumnya yang sudah mendukung updater, buka **Bantuan → Periksa Update…** atau **Help → Check for Updates…**. Setelah pemasangan dan mulai ulang, pastikan nomor versi di **Tentang** atau **About** sesuai dengan rilis baru.
