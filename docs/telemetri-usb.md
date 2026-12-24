# Format telemetri Live USB

[← Indeks dokumentasi](README.md) · [Panduan penggunaan](penggunaan.md#hubungkan-stasiun-melalui-usb) · [Fixture dan pengujian](pengujian.md#fixture-telemetri)

🔌 **Protokol** · [Format yang didukung](#format-yang-didukung) · [Identitas stasiun](#identitas-stasiun) · [Contoh frame](#contoh-frame)

🔎 **Kolom diagnostik** · [Pembacaan ADC](#identitas-dan-pembacaan-adc) · [Masukan dan waktu](#masukan-sleep-heater-dan-waktu) · [Status operasi](#diagnostik-operasi)

📈 **Monitor** · [Frame `t210_ui`](#frame-pasangan-nextion) · [Ketersediaan data](#kapan-data-muncul-di-monitor)

SolderLink membuka port COM pada **115200 baud, 8N1**, lalu mengaktifkan **DTR**. Setiap frame telemetri memakai satu baris teks ASCII dengan token yang dipisahkan spasi. Parser menerima baris yang diakhiri `\r\n` atau `\n`, dengan batas **640 byte sebelum `\n`**, termasuk `\r` jika memakai CRLF. [Parser Live USB](../src-tauri/src/usb_frame.rs)

## Format yang didukung

| Format | Keterangan |
| --- | --- |
| `main_off_only` | Laporan diagnostik dengan interval nominal 200 ms pada firmware rujukan. Frame `t210_ui` bisa melengkapi pembacaan. [Contoh frame](#contoh-frame) · [Pengiriman di firmware](https://github.com/baaaaan1/T210-High-End/blob/f7fbac0/src/core/app_measurements.cpp#L133) |
| `t210_status v=2` | Laporan dengan profil `OFF` atau `BENCH`. SolderLink memasangkan laporan `BENCH` dengan `t210_ui v=2` jika `frame`, `snapshot_us`, dan `sample_us` sama. Aplikasi menunggu pasangan hingga 400 ms dan langsung memproses laporan `OFF`. [Cuplikan COM4](../src-tauri/tests/fixtures/t210_usb_v2.com4.txt) |

Parser mengabaikan CSV T210 Connect lama. [Cuplikan CSV lama](../src-tauri/tests/fixtures/legacy_usb_com4.txt)

## Identitas stasiun

Firmware yang mendukung `device_info` mengirim banner saat USB CDC siap dengan DTR aktif. Banner diulang sekitar sekali per detik saat TX tersedia, termasuk saat **USB Monitoring** dimatikan. SolderLink membaca banner secara pasif.

```text
device_info model=T210 protocol=1 fw=11 cal=Nepto ver=1
device_info model=T210 protocol=1 fw=9
device_info model=T210 protocol=1 fw=bench
```

| Kolom | Penggunaan di SolderLink |
| --- | --- |
| `model` | Model perangkat. Nilai yang didukung adalah `T210`, `T115`, `T245`, dan `T12`. |
| `protocol` | Versi format banner. SolderLink menerima `1`. |
| `cal` | Nama kalibrasi opsional yang ditampilkan sebelum versi. |
| `ver` | Versi opsional untuk tampilan. Jika kosong, SolderLink memakai `fw`. |
| `fw` | Nomor urut firmware USB atau ID profil diagnostik. Banner lama tanpa `fw` tetap diterima. |

Ketiga contoh di atas tampil sebagai **Nepto v1**, **v9**, dan **bench**. SolderLink menambahkan awalan `v` untuk versi numerik dan mempertahankan ID seperti `bench_service` apa adanya.

> [!NOTE]
> Setelah pemasangan, panel **Firmware** memakai aturan tampilan yang sama untuk respons `t210_update info` dari `GET_INFO`. Updater membandingkan nomor urut paket dengan `fw` sebelum transfer dan memverifikasi `fw` setelah stasiun kembali ke CDC.

Parser mengumpulkan data hingga `\n`, membuang `\r` di akhir baris, lalu membaca token `key=value` setelah awalan `device_info `. Urutan token boleh berubah. Identitas berlaku selama koneksi USB tersebut dan dikosongkan saat putus. Status pembacaan dan grafik mengikuti frame telemetri. [Tampilan versi di Diagnostics](penggunaan.md#lihat-versi-firmware-stasiun)

## Contoh frame

Contoh berikut berasal dari tes host firmware `T210-High-End` commit `f7fbac0` yang memakai ADC dan USB mock. Pada format ringkas, `hc_est_uV` langsung mengikuti `fresh` dan `sleep_raw` langsung mengikuti `ref=RAIL_EST`. Parser menerima format ringkas dan format lengkap dengan kolom ADC dan estimasi NTC. [Fixture `main_off_only`](../src-tauri/tests/fixtures/main_off_only.host.txt) · [Asal fixture](pengujian.md#fixture-telemetri).

```text
main_off_only init=OK frame=1 fresh=1 pa0_mean=54.000 pa2_mean=1680.000 pb1_mean=2725.000 hc_est_uV=24316715 ref=RAIL_EST ntc_ref_est_C=35.0 ntc_ref=RATIOMETRIC_ASSUMED sleep_raw=1 sleep_active=0 sleep_valid=0 heater_cmd=LOW scheduler=UNBOUND snapshot_us=201000 sample_us=1400 clock_valid=1 MODE=DISABLED COMMISSIONING=0 CAL=UNKNOWN TEMP_C=N/A DUTY %=N/A NTC_REQUIRED=1 NTC=UNKNOWN NTC_C=N/A VIN_REQUIRED=1 VIN=UNKNOWN VIN_V=N/A CJC_C=N/A AUX_PROTECTION=UNAVAILABLE F=0 I=3FF
```

## Identitas dan pembacaan ADC

| Kolom | Arti dan format |
| --- | --- |
| `main_off_only` | Token pertama yang mengidentifikasi laporan diagnostik dari build dengan heater OFF. |
| `init` | Status inisialisasi ADC diagnostik. `OK` berarti berhasil. Nilai seperti `CLOCK`, `CALIBRATION`, atau `SELF_TEST` menunjukkan tahap saat inisialisasi berhenti. |
| `frame` | ID akuisisi ADC PA0 yang dilaporkan, berupa `u32` desimal. |
| `fresh` | `1` berarti scan ketiga kanal valid dengan ID frame yang sama dan usia akuisisi PA0 paling lama 400 ms pada firmware rujukan. `0` berarti sampel belum siap, tidak valid, atau kedaluwarsa. |
| `pa0_mean` | Rata-rata 16 sampel ADC 12-bit kanal PA0, yaitu masukan pengukuran tip. Kirim `0–4095` dalam **ADC counts** dengan titik desimal, misalnya `54.000`. `0` adalah pembacaan yang valid bagi parser. |
| `pa2_mean` | Rata-rata 16 sampel ADC kanal PA2 dalam **ADC counts**. Kanal ini membaca pembagi NTC dan dipakai firmware untuk menghitung `ntc_ref_est_C`. |
| `pb1_mean` | Rata-rata 16 sampel ADC kanal PB1 dalam **ADC counts**. Kanal ini membaca pembagi tegangan suplai HC dan dipakai firmware untuk menghitung `hc_est_uV`. |
| `hc_est_uV` | Estimasi tegangan suplai HC dari PB1 memakai faktor pembagi nominal 11. Kirim `u32` desimal dalam **µV**, atau `NA` jika estimasi tidak tersedia. |
| `ref` | Nilai tetap `RAIL_EST`. Estimasi tegangan HC menggunakan rail board nominal 3,322 V sebagai referensi ADC pada firmware rujukan. |
| `ntc_ref_est_C` | Estimasi suhu NTC dalam **°C** dari pembacaan PA2, pull-up nominal 10 kΩ, dan kurva resistansi NTC. Kirim angka desimal dengan titik atau `N/A` jika estimasi tidak tersedia. |
| `ntc_ref` | Nilai tetap `RATIOMETRIC_ASSUMED`. Perhitungan mengasumsikan pembagi NTC dan ADC memakai tegangan referensi yang sama. |

Pada contoh, **Supply Voltage Estimate** di grup **Power** tampil sebagai `24 V`. Nilai `24316715 µV` dikonversi menjadi `24,316715 V` sebelum dibulatkan untuk tampilan.

## Masukan sleep, heater, dan waktu

| Kolom | Arti dan format |
| --- | --- |
| `sleep_raw` | Level listrik masukan sleep pada PB5. `0` untuk LOW dan `1` untuk HIGH. |
| `sleep_active` | Indikasi sleep berdasarkan logika aktif-rendah. `1` saat PB5 LOW dan `0` saat PB5 HIGH. Tafsirkan bersama `sleep_valid`. |
| `sleep_valid` | Status validasi konfigurasi dan waktu masukan sleep. `1` jika valid dan `0` jika belum valid. |
| `heater_cmd` | Level perintah keluaran heater. Build ini mengirim `LOW` untuk perintah heater OFF. |
| `scheduler` | Nilai tetap `UNBOUND` yang menunjukkan penjadwal kontrol heater belum terhubung pada build ini. |
| `snapshot_us` | Waktu firmware saat membentuk laporan, dalam **µs** sebagai `u32` desimal dari `micros()`. |
| `sample_us` | Waktu selesai akuisisi ADC PA0 dalam **µs**, sebagai `u32` desimal. Firmware mengirim `0` ketika `fresh=0`. |
| `clock_valid` | Status validasi clock firmware. `1` jika valid dan `0` jika firmware mendeteksi masalah kontinuitas waktu. |

## Diagnostik operasi

| Kolom | Arti dan format |
| --- | --- |
| `MODE` | Keadaan operasi firmware, misalnya `DISABLED` saat idle, `SLEEP` saat tidur, atau `FAULT` saat gangguan terkunci. |
| `COMMISSIONING` | Flag fitur commissioning heater. `0` berarti dinonaktifkan dan `1` diaktifkan. |
| `CAL` | Status validasi kalibrasi suhu tip. Nilainya `UNKNOWN`, `INVALID`, atau `VALID`. |
| `TEMP_C` | Suhu tip terkalibrasi dalam **°C**. Firmware `main_off_only` mengirim `N/A`. |
| `DUTY %=` | Persentase waktu ON heater terhadap satu periode kontrol penuh. Kolom ini memakai dua token, seperti `DUTY %=N/A` pada build ini. |
| `NTC_REQUIRED` | Syarat interlock NTC. `1` berarti validasi NTC diwajibkan dan `0` berarti opsional. |
| `NTC` | Status validasi NTC untuk proteksi. `UNKNOWN` berarti belum divalidasi, `INVALID` berarti pembacaan tidak sah, dan `VALID` berarti lolos validasi. |
| `NTC_C` | Suhu NTC yang tervalidasi dalam **°C**. Build ini mengirim `N/A`. Estimasi diagnostik tersedia melalui `ntc_ref_est_C`. |
| `VIN_REQUIRED` | Syarat interlock tegangan masukan. `1` berarti validasi tegangan diwajibkan dan `0` berarti opsional. |
| `VIN` | Status validasi tegangan masukan untuk proteksi, dengan nilai `UNKNOWN`, `INVALID`, atau `VALID`. |
| `VIN_V` | Tegangan masukan yang tervalidasi dalam **V**. Build ini mengirim `N/A`. Estimasi diagnostik tersedia melalui `hc_est_uV`. |
| `CJC_C` | Suhu referensi sambungan dingin termokopel untuk kompensasi dalam **°C**. Build ini mengirim `N/A`. |
| `AUX_PROTECTION` | Status ketersediaan proteksi NTC dan tegangan. Nilai `UNAVAILABLE` menandakan proteksi tersebut belum tersedia pada build ini. |
| `F` | Masker bit gangguan firmware, berupa `u32` heksadesimal tanpa awalan `0x`. `F=0` berarti tidak ada bit gangguan aktif. `F=100` menandai `ADC_TIMEOUT`. |
| `I` | Masker bit alasan heater diblokir, berupa `u32` heksadesimal tanpa awalan `0x`. `I=3FF` berarti bit 0 hingga 9 aktif pada firmware rujukan. |

Definisi status, satuan diagnostik, dan posisi bit mengikuti firmware `T210-High-End`. [Format diagnostik](https://github.com/baaaaan1/T210-High-End/blob/f7fbac0/include/core/operational_diagnostics.h#L103) · [Enum gangguan dan interlock](https://github.com/baaaaan1/T210-High-End/blob/f7fbac0/include/core/heater_driver.h#L8).

## Frame pasangan Nextion

Pada format `main_off_only`, aplikasi memasangkan `t210_ui` jika `frame` dan `snapshot_us` sama dalam satu koneksi. Jika pasangan belum tiba setelah jendela 100 ms, aplikasi menampilkan diagnostik dari `main_off_only`. Pada format ringkas, `memory` langsung mengikuti `power_mode`. Format lengkap juga menerima `tip_condition` di antaranya. [Tangkapan format ringkas dari COM4](../src-tauri/tests/fixtures/t210_ui.compact.com4.txt) · [Tangkapan format lengkap dari COM4](../src-tauri/tests/fixtures/t210_ui.com4.txt).

- **Setpoint** adalah suhu yang dipilih pengguna dalam °C. Target efektif saat standby dapat berbeda.
- **Status** memakai ID ikon `condition`. ID `8` tampil sebagai **Sleep**, `9` **Standby**, `10` **Locked**, `11` **Heatup**, `12` **Cooling**, dan `13` **Stable**. ID lain tampil sebagai angka.
- **Standby State** di **Diagnostics** menampilkan pengaturan standby dari `standby_state`. Nilai `0` tampil sebagai **Off** dan `1` sebagai **On**. Ketika perangkat sedang standby, **Status** menampilkan **Standby** dari `condition=9`.
- **Actual** memakai nilai `actual_temp` yang ditampilkan Nextion. Jika nilai itu tidak tersedia, Monitor memakai `TEMP_C` jika tersedia. `N/A` dan `OVR` menandakan pembacaan Nextion tidak tersedia.
- **Power** menampilkan duty pemanas dalam persen. Angka dan grafik memakai nilai `DUTY %=` jika tersedia atau indikator Nextion sebagai cadangan. Indikator Nextion relatif terhadap batas pulsa yang berlaku. Saat `DUTY %=` tersedia, indikator itu ditampilkan di **Diagnostics** sebagai **Power (Nextion)**.
- **Diagnostics** menampilkan **System Condition** dari `stateText`, pengaturan standby, **Buzzer Sound**, mode daya, serta memori M1–M5 sebagai informasi baca-saja. Label dan grup tanpa nilai disembunyikan. Misalnya, firmware lama yang belum mengirim `standby_state` tetap dapat menampilkan waktu dan suhu standby.

## Kapan data muncul di Monitor

- **Terhubung** (**Connected**) muncul setelah frame lengkap dengan `init=OK`, `fresh=1`, dan `clock_valid=1`. Pada format lengkap, `pa0_mean` juga harus numerik dan valid. Estimasi suplai dan NTC boleh memakai penanda data kosong sesuai tabel.
- Frame lengkap dengan `fresh=0`, `clock_valid=0`, atau status `init` selain `OK` membuat pembacaan **Stale** dan membuat celah pada grafik. Pengaturan dan status dari pasangan `t210_ui` tetap dapat ditampilkan. Untuk scan yang belum tersedia, firmware rujukan mengirim `fresh=0`, kanal ADC dan `hc_est_uV` sebagai `NA`, serta `ntc_ref_est_C=N/A`.
- Parser menerima `MODE=BOOT SAFE` dan `MODE=SELF TEST`, serta memeriksa urutan kolom sampai `F` dan `I`. Baris yang terpotong, bertanda `ABORTED`, atau memakai format CSV lama diabaikan.
- Grafik memberi celah saat jarak antarsampel melebihi **300 ms**. Setelah **1 detik** tanpa frame lengkap, dihitung sejak port dibuka atau laporan terakhir diterima, aplikasi mengosongkan **Status** dan menandai sesi **Stale**. Periksa port COM dan pastikan **USB Monitoring** di halaman **General** stasiun aktif. [Ambang grafik](../src/telemetry.ts#L8) · [Ambang data kedaluwarsa](../src-tauri/src/usb_telemetry.rs#L27).
