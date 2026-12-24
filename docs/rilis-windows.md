# Kompilasi dan rilis Windows

[← Indeks dokumentasi](README.md) · [Panduan pengujian](pengujian.md) · [Workflow rilis](../.github/workflows/release-windows.yml)

[🛠️ Kompilasi lokal](#kompilasi-lokal) · [🔑 Kunci updater desktop](#updater-aplikasi-desktop) · [🔐 Kunci firmware T210](#verifikasi-firmware-t210) · [📦 Penerbitan](#terbitkan-rilis)

## Kompilasi lokal

Siapkan [prasyarat Windows](../README.md#prasyarat), lalu jalankan `npm ci` dari direktori proyek. Gunakan salah satu perintah berikut.

| Hasil | Perintah | Lokasi |
| --- | --- | --- |
| Installer NSIS x64 | `npm run tauri build` | `src-tauri/target/release/bundle/nsis/` |
| Aplikasi debug dengan aset tertanam | `npm run tauri build -- --debug --no-bundle` | `src-tauri/target/debug/solderlink.exe` |

> [!NOTE]
> Build lokal tanpa kunci tetap mendukung pemantauan. Untuk menguji pemasangan firmware lewat USB, isi `SOLDERLINK_T210_FIRMWARE_PUBLIC_KEY_HEX` di sesi PowerShell sebelum kompilasi. [Siapkan kunci firmware](#verifikasi-firmware-t210)

## Siapkan penandatanganan

| Kunci | Fungsi |
| --- | --- |
| [Updater desktop](#updater-aplikasi-desktop) | GitHub Actions menandatangani installer. SolderLink memeriksa tanda tangan sebelum memasang pembaruan aplikasi. |
| [Firmware T210](#verifikasi-firmware-t210) | SolderLink memakai kunci publik T210 untuk memverifikasi paket `.t210` sebelum memulai transfer USB. |

### Updater aplikasi desktop

Aplikasi mengambil `latest.json` dan installer dari GitHub Releases di repositori `baaaaan1/SolderLink`. Kedua aset tersebut perlu dapat diakses oleh aplikasi yang telah terpasang.

1. Gunakan kembali pasangan kunci updater T210 Link agar instalasi lama dapat memverifikasi pembaruan. Untuk instalasi proyek baru, buat pasangan kunci updater sekali. Simpan kunci privat dan kata sandinya di tempat aman. [Panduan updater Tauri](https://v2.tauri.app/plugin/updater/)

   ```powershell
   npm run tauri signer generate -- --write-keys "$env:USERPROFILE\.tauri\t210-link.key"
   ```

2. Di GitHub, buka **Settings → Secrets and variables → Actions**, lalu masukkan nilai berikut.

   | Jenis | Nama | Nilai |
   | --- | --- | --- |
   | Variable | `TAURI_UPDATER_PUBLIC_KEY` | Isi `t210-link.key.pub` |
   | Secret | `TAURI_SIGNING_PRIVATE_KEY` | Isi `t210-link.key` |
   | Secret | `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Kata sandi, jika kunci dilindungi kata sandi |

### Verifikasi firmware T210

1. Ambil `t210-public.key` (raw 32 byte) dari tim rilis firmware T210. Gunakan kunci yang cocok dengan bootloader USB v3 yang didistribusikan. [Panduan penandatanganan firmware](https://github.com/baaaaan1/T210-High-End/blob/main/wiki/usb-update.md#siapkan-pasangan-kunci)
2. Dari folder yang berisi file tersebut, ubah kunci menjadi 64 karakter heksadesimal.

   ```powershell
   $firmwareKeyPath = (Resolve-Path -LiteralPath 't210-public.key').Path
   $firmwareKeyHex = [BitConverter]::ToString([IO.File]::ReadAllBytes($firmwareKeyPath)).Replace('-', '')
   $firmwareKeyHex
   ```

3. Di GitHub **Settings → Secrets and variables → Actions**, simpan hasilnya sebagai **Variable** `SOLDERLINK_T210_FIRMWARE_PUBLIC_KEY_HEX`. Workflow rilis menanamkan kunci ini ke aplikasi. Untuk build lokal, gunakan `$env:SOLDERLINK_T210_FIRMWARE_PUBLIC_KEY_HEX = $firmwareKeyHex` di sesi yang sama.

## Terbitkan rilis

1. **Samakan versi** di `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, dan `src-tauri/tauri.conf.json`. Jalankan pemeriksaan otomatis dan ajukan pull request ke `main`. [Pengujian](pengujian.md#pemeriksaan-otomatis) · [Panduan kontribusi](../CONTRIBUTING.md#ajukan-pull-request)
2. **Buat tag.** Setelah pull request digabung, perbarui checkout lokal `main`. Buat tag `vX.Y.Z` dari commit rilis di `main`. Workflow memakai anotasi tag sebagai catatan rilis.

   ```powershell
   $versiRilis = (Get-Content -Raw src-tauri/tauri.conf.json | ConvertFrom-Json).version
   git tag -a "v$versiRilis" -m "Ringkasan perubahan rilis"
   if ($LASTEXITCODE -ne 0) { throw "Tag v$versiRilis gagal dibuat." }
   git push origin "refs/tags/v$versiRilis"
   ```

3. **Periksa draf.** Tunggu workflow **Release Windows installer** selesai. Pastikan draf memuat installer NSIS x64, tanda tangan `.sig`, dan `latest.json`. Uji installer dengan paket `.t210` resmi sebelum menerbitkan draf sebagai **Latest**. [GitHub Releases](https://github.com/baaaaan1/SolderLink/releases) · [Uji firmware di Windows](pengujian.md#uji-pembaruan-firmware-di-windows)
4. **Uji pembaruan desktop.** Dari versi sebelumnya yang mendukung updater, buka **Bantuan → Periksa Update…** atau **Help → Check for Updates…**. Pasang pembaruan. Setelah aplikasi dimulai ulang, cocokkan nomor versi di **Tentang** atau **About** dengan rilis baru.
