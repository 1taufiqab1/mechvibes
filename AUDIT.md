# AUDIT.md — Mechvibes

## Scope

- Repository: `1taufiqab1/mechvibes`
- Audited branch only: `security/privacy-soundpack-hardening`
- Source commit at tree scan: `b0cb528b084ccbd8f49589c53bb4b61a31772388`
- Recursive Git tree: 316 files; 60 directories; GitHub reported `truncated=false`.
- No other branch was inspected.
- This document is committed to this branch only. It does not change application source code.

## Checklist

- `[x]` = entire file content was fetched and read.
- `[ ]` = file was only partly read, or output was truncated.
- `[ ]` = not read completely. This includes files whose contents were only partly read or whose output was truncated. Binary assets are also left unchecked unless their contents were actually inspected.

**Current status: 19 complete, 297 not read completely.** This is not a completed full-repository audit. Only files marked `[x]` were read in full; every `[ ]` file remains unaudited or incompletely read. The checklist reflects only what was verifiably read during this audit session.

## Temuan yang berdampak pada pengguna biasa

### 1. Belum ada malicious payload yang terverifikasi pada jalur yang sudah dibaca

Pada file runtime yang sudah dibaca lengkap atau sebagian, belum ditemukan pengiriman isi ketikan, perekaman audio mikrofon, penyalinan file pribadi ke server, atau pemasangan update tanpa tindakan pengguna. Kesimpulan ini terbatas pada file yang ditandai `[x]`; file lainnya belum dibaca secara utuh dan tidak dianggap lolos pemeriksaan.

### 2. Pemantauan keyboard dan mouse global memang bagian dari fungsi aplikasi

Mechvibes membaca event keyboard/mouse ketika aplikasi lain sedang aktif agar dapat memutar suara. Jalur aplikasi yang diperiksa mengubah event fisik menjadi label tombol seperti `KeyA` atau `Enter`, lalu meneruskannya ke audio engine. Pada jalur listener Mechvibes yang dibaca, field teks `Event.name` dari `rdev` tidak digunakan. Tidak ditemukan penyimpanan riwayat teks ketikan pada jalur tersebut.

Ini tetap berarti aplikasi membutuhkan izin pemantauan input tingkat sistem: Accessibility/Input Monitoring di macOS atau akses perangkat input di Linux, bergantung metode listener. Pengguna yang tidak nyaman memberikan izin global tersebut sebaiknya tidak menjalankan aplikasi ini.

### 3. Kode updater ada, tetapi pemanggilan otomatisnya belum terbukti

`src/utils/auto_updater.rs` berisi fungsi untuk meminta metadata rilis GitHub. Bila fungsi itu dipanggil, GitHub dapat melihat alamat IP koneksi dan User-Agent yang memuat versi aplikasi. Saya belum menemukan pemanggilan yang memastikan fungsi pemeriksaan tersebut berjalan pada startup dari callsite utama/UI yang diperiksa. Karena itu audit ini tidak menyimpulkan bahwa pengecekan otomatis benar-benar aktif pada build branch ini.

Jalur unduh/pasang yang terlihat berada di tombol **Update now** dan memerlukan klik pengguna. URL unduhan dibatasi ke HTTPS release asset repository resmi dan file diverifikasi dengan checksum sebelum installer dijalankan. Ini bukan bukti bahwa semua kode updater telah diperiksa lengkap; modul updater masih berstatus parsial.

### 4. Telemetry default build

Dari deklarasi fitur yang terlihat pada `Cargo.toml`, feature telemetry bukan bagian dari default feature set. Karena isi lengkap beberapa file konfigurasi/build belum ditinjau, status ini perlu dianggap sebagai pembacaan konfigurasi yang belum menjadi verifikasi build final. Jika telemetry diaktifkan saat compile dan opsi config dinyalakan, fungsi telemetry dapat mengirim metadata penggunaan yang dijelaskan oleh implementasinya. Tidak ada bukti bahwa isi ketikan dikirim melalui telemetry.

### 5. Pemeriksaan aktivitas mikrofon bukan perekaman

Implementasi watcher mikrofon yang terlihat memeriksa apakah sesi perekaman sedang aktif supaya Mechvibes dapat mute saat panggilan/rekaman. Bagian yang diperiksa tidak membuka stream mikrofon atau membaca sampel audio.

### 6. Import soundpack dan tema

Kode validator/installer yang sempat diperiksa menerapkan validasi path, penolakan path traversal/entri duplikat, dan batas ukuran ekstraksi. Loader audio memproses file soundpack sebagai data audio. Namun modul installer/validator/loader belum seluruhnya dibaca sampai akhir dan soundpack pihak ketiga tetap merupakan konten eksternal; jangan impor pack dari sumber yang tidak dipercaya.

### 7. Perilaku lokal lain yang sempat diperiksa

- Auto-start default terlihat nonaktif; pendaftaran login item dilakukan melalui pilihan pengguna di Settings.
- Migrasi soundpack Mechvibes lama menyalin folder lokal dan menggunakan marker agar tidak mengulang impor.
- Log debug disimpan di buffer memori; ekspor log merupakan tindakan pengguna. Isi log dapat mengandung path lokal dan detail diagnostik, jadi periksa sebelum membagikannya.
- Suara Mood bawaan menggunakan aset lokal dan keadaan awalnya paused; suara tambahan berasal dari file yang dipilih pengguna.

## Batasan audit

Audit belum selesai karena 297 file belum dibaca secara utuh. File yang sempat terbaca sebagian juga sengaja ditandai `[ ]` dan dihitung sebagai belum diaudit. Tidak ada klaim bahwa file yang belum diperiksa aman. Belum dilakukan build ulang, eksekusi dinamis, atau pemindaian malware pada binary. Untuk tujuan build sekali lalu dipakai lama, jangan anggap dokumen ini sebagai jaminan keamanan penuh sebelum semua checklist `[ ]` selesai diperiksa.

## Complete file tree

Tree berikut dibuat dari recursive Git tree branch yang ditentukan di bagian Scope. Semua file ditampilkan tepat satu kali; status checklist melekat pada setiap file.

```text
mechvibes/
├── .githooks/
│   ├── [ ] pre-commit
│   └── [ ] pre-push
├── .github/
│   ├── actions/
│   │   └── linux-system-deps/
│   │       └── [ ] action.yml
│   └── workflows/
│       ├── [ ] announce-release.yml
│       ├── [ ] ci.yml
│       └── [ ] winget.yml
├── [ ] .gitignore
├── [ ] .mise.toml
├── [ ] .prettierrc.json
├── [ ] .repomixignore
├── [ ] AppImageBuilder.yml
├── assets/
│   ├── [ ] app.manifest
│   ├── [ ] favicon.ico
│   ├── fonts/
│   │   ├── [ ] Lato-Black.ttf
│   │   ├── [ ] Lato-BlackItalic.ttf
│   │   ├── [ ] Lato-Bold.ttf
│   │   ├── [ ] Lato-BoldItalic.ttf
│   │   ├── [ ] Lato-Italic.ttf
│   │   ├── [ ] Lato-Light.ttf
│   │   ├── [ ] Lato-LightItalic.ttf
│   │   ├── [ ] Lato-Regular.ttf
│   │   ├── [ ] Lato-Thin.ttf
│   │   └── [ ] Lato-ThinItalic.ttf
│   ├── [ ] icon.ico
│   ├── [ ] icon.png
│   ├── sounds/
│   │   ├── [ ] chatter.mp3
│   │   ├── [ ] cricket.mp3
│   │   ├── [ ] fire.mp3
│   │   ├── [ ] forest.mp3
│   │   ├── [ ] ocean.mp3
│   │   ├── [ ] rain.mp3
│   │   ├── [ ] river.mp3
│   │   ├── [ ] stream.mp3
│   │   ├── [ ] thunderstorm.mp3
│   │   └── [ ] wind.mp3
│   ├── starter-themes/
│   │   ├── [ ] .gitattributes
│   │   ├── [ ] CREDITS.md
│   │   ├── [ ] midnight-blue.mvtheme
│   │   ├── [ ] rainy-cafe.mvtheme
│   │   ├── [ ] retro-beige.mvtheme
│   │   └── [ ] rgb-night.mvtheme
│   ├── [ ] style.css
│   └── [ ] theme-file.ico
├── [ ] build.rs
├── [ ] Cargo.lock
├── [ ] Cargo.lock.backup
├── [ ] Cargo.toml
├── [ ] CHANGELOG.md
├── [ ] CLAUDE.md
├── [ ] Dioxus.toml
├── docs/
│   ├── [ ] 260731-input-audio-refactor-plan.md
│   ├── [ ] codebase-summary.md
│   ├── [ ] deployment-guide.md
│   ├── images/
│   │   └── [ ] cover.webp
│   ├── [ ] soundpack-config-v2.md
│   ├── [ ] soundpack-config-v2.schema.json
│   ├── [ ] system-architecture.md
│   └── [ ] theme-file-format.md
├── [ ] favicon.ico
├── installer/
│   └── windows/
│       └── [ ] mechvibes-setup.iss
├── [ ] LICENSE
├── [ ] mechvibes.desktop
├── [ ] package.json
├── packaging/
│   └── linux/
│       ├── [ ] application-x-mechvibes-theme.png
│       └── [ ] mechvibes.xml
├── patches/
│   └── rdev/
│       ├── [ ] .cargo_vcs_info.json
│       ├── [ ] .cargo-ok
│       ├── .github/
│       │   └── workflows/
│       │       └── [ ] rust.yml
│       ├── [ ] .gitignore
│       ├── [ ] Cargo.toml
│       ├── [ ] Cargo.toml.orig
│       ├── examples/
│       │   ├── [ ] channel.rs
│       │   ├── [ ] display.rs
│       │   ├── [ ] grab.rs
│       │   ├── [ ] keyboard_state.rs
│       │   ├── [ ] listen.rs
│       │   ├── [ ] serialize.rs
│       │   ├── [ ] simulate.rs
│       │   └── [ ] tokio_channel.rs
│       ├── [ ] LICENSE
│       ├── [ ] README.md
│       ├── [ ] README.tpl
│       ├── [ ] rustfmt.toml
│       ├── src/
│       │   ├── [ ] lib.rs
│       │   ├── linux/
│       │   │   ├── [ ] common.rs
│       │   │   ├── [ ] display.rs
│       │   │   ├── [ ] grab.rs
│       │   │   ├── [ ] keyboard.rs
│       │   │   ├── [ ] keycodes.rs
│       │   │   ├── [x] listen.rs
│       │   │   ├── [ ] mod.rs
│       │   │   └── [ ] simulate.rs
│       │   ├── macos/
│       │   │   ├── [ ] common.rs
│       │   │   ├── [ ] display.rs
│       │   │   ├── [ ] grab.rs
│       │   │   ├── [x] keyboard.rs
│       │   │   ├── [ ] keycodes.rs
│       │   │   ├── [x] listen.rs
│       │   │   ├── [ ] mod.rs
│       │   │   └── [ ] simulate.rs
│       │   ├── [ ] rdev.rs
│       │   └── windows/
│       │       ├── [x] common.rs
│       │       ├── [ ] display.rs
│       │       ├── [x] grab.rs
│       │       ├── [x] keyboard.rs
│       │       ├── [ ] keycodes.rs
│       │       ├── [x] listen.rs
│       │       ├── [ ] mod.rs
│       │       └── [ ] simulate.rs
│       └── tests/
│           ├── [ ] grab.rs
│           └── [ ] listen_and_simulate.rs
├── [ ] pnpm-lock.yaml
├── [ ] pnpm-workspace.yaml
├── [ ] postcss.config.js
├── [ ] README-macos.txt
├── [ ] README.md
├── scripts/
│   ├── [ ] build-linux-appimage.sh
│   ├── [ ] build-macos-app.sh
│   ├── [ ] build-windows-installer.ps1
│   ├── [ ] bump-version.ps1
│   ├── [ ] ci-check.sh
│   ├── [ ] extract-changelog.ps1
│   └── lib/
│       └── [ ] common.sh
├── soundpacks/
│   ├── keyboard/
│   │   ├── cherrymx-black-abs/
│   │   │   ├── [ ] black.jpg
│   │   │   ├── [ ] config.json
│   │   │   └── [ ] sound.ogg
│   │   ├── cherrymx-black-pbt/
│   │   │   ├── [ ] black.jpg
│   │   │   ├── [ ] config.json
│   │   │   └── [ ] sound.ogg
│   │   ├── cherrymx-blue-abs/
│   │   │   ├── [ ] blue.jpg
│   │   │   ├── [ ] config.json
│   │   │   └── [ ] sound.ogg
│   │   ├── cherrymx-blue-pbt/
│   │   │   ├── [ ] blue.jpg
│   │   │   ├── [ ] config.json
│   │   │   └── [ ] sound.ogg
│   │   ├── cherrymx-brown-abs/
│   │   │   ├── [ ] brown.jpg
│   │   │   ├── [ ] config.json
│   │   │   └── [ ] sound.ogg
│   │   ├── cherrymx-brown-pbt/
│   │   │   ├── [ ] brown.jpg
│   │   │   ├── [ ] config.json
│   │   │   └── [ ] sound.ogg
│   │   ├── cherrymx-red-abs/
│   │   │   ├── [ ] config.json
│   │   │   ├── [ ] red.jpg
│   │   │   └── [ ] sound.ogg
│   │   ├── eg-crystal-purple/
│   │   │   ├── [ ] config.json
│   │   │   └── [ ] purple.ogg
│   │   ├── eg-oreo/
│   │   │   ├── [ ] config.json
│   │   │   ├── [ ] oreo.jpg
│   │   │   └── [ ] oreo.ogg
│   │   ├── eg-oreo-classic/
│   │   │   ├── [ ] config.json
│   │   │   ├── [ ] oreo.jpg
│   │   │   └── [ ] oreo.ogg
│   │   └── topre-purple-hybrid-pbt/
│   │       ├── [ ] config.json
│   │       ├── [ ] sound.ogg
│   │       └── [ ] topre.jpg
│   └── mouse/
│       ├── chat/
│       │   ├── [ ] chat.mp3
│       │   └── [ ] config.json
│       ├── ping/
│       │   ├── [ ] config.json
│       │   └── [ ] ping.mp3
│       ├── vibrate/
│       │   ├── [ ] config.json
│       │   └── [ ] vibrate.mp3
│       └── wooden/
│           ├── [ ] config.json
│           └── [ ] wooden.mp3
├── src/
│   ├── bin/
│   │   └── [ ] pack_convert.rs
│   ├── build_support/
│   │   └── [ ] old_webkit_colors.rs
│   ├── components/
│   │   ├── [x] app_info.rs
│   │   ├── customize/
│   │   │   ├── [ ] background_tab.rs
│   │   │   ├── [ ] colors_editor_modal.rs
│   │   │   ├── [ ] colors_tab.rs
│   │   │   ├── [ ] current_theme_row.rs
│   │   │   ├── [ ] customize_tabs.rs
│   │   │   ├── [ ] logo_tab.rs
│   │   │   ├── [ ] look_editor.rs
│   │   │   ├── [ ] mod.rs
│   │   │   ├── [ ] part_panel.rs
│   │   │   ├── [ ] rename_modal.rs
│   │   │   ├── [ ] theme_card.rs
│   │   │   └── [ ] themes_tab.rs
│   │   ├── [ ] debug_log_viewer.rs
│   │   ├── [ ] device_selector.rs
│   │   ├── [x] dock.rs
│   │   ├── [ ] header.rs
│   │   ├── [ ] logo.rs
│   │   ├── [ ] mod.rs
│   │   ├── pages/
│   │   │   ├── [ ] customize.rs
│   │   │   ├── [ ] home.rs
│   │   │   ├── [ ] mod.rs
│   │   │   ├── [ ] mood.rs
│   │   │   ├── [ ] settings.rs
│   │   │   └── [ ] soundpacks.rs
│   │   ├── [ ] soundpack_selector.rs
│   │   ├── [ ] theme_share.rs
│   │   ├── [ ] titlebar.rs
│   │   ├── ui/
│   │   │   ├── [ ] collapse.rs
│   │   │   ├── [ ] color_picker.rs
│   │   │   ├── [ ] confirm_delete_modal.rs
│   │   │   ├── [ ] confirm_modal.rs
│   │   │   ├── [ ] fill_field.rs
│   │   │   ├── [ ] image_picker.rs
│   │   │   ├── [ ] library_install_modal.rs
│   │   │   ├── [ ] mod.rs
│   │   │   ├── [ ] pack_cover.rs
│   │   │   ├── [ ] page_header.rs
│   │   │   ├── [ ] popover_dropdown.rs
│   │   │   ├── [ ] progress_step.rs
│   │   │   ├── [ ] soundpack_import_modal.rs
│   │   │   ├── [ ] soundpack_manager.rs
│   │   │   ├── [ ] soundpack_table.rs
│   │   │   ├── [ ] theme_import_modal.rs
│   │   │   ├── [ ] toast.rs
│   │   │   └── [ ] toggler.rs
│   │   ├── [x] update_button.rs
│   │   ├── [ ] volume_slider.rs
│   │   └── [ ] window_controller.rs
│   ├── libs/
│   │   ├── audio/
│   │   │   ├── [ ] audio_context.rs
│   │   │   ├── [ ] engine.rs
│   │   │   ├── [ ] mod.rs
│   │   │   ├── [ ] resampler.rs
│   │   │   └── [ ] soundpack_loader.rs
│   │   ├── [ ] bootstrap.rs
│   │   ├── [ ] cli_args.rs
│   │   ├── [ ] console_attach.rs
│   │   ├── [x] device_manager.rs
│   │   ├── [ ] evdev_input_listener.rs
│   │   ├── [ ] file_server.rs
│   │   ├── [x] focused_input_listener.rs
│   │   ├── [ ] headless.rs
│   │   ├── [ ] input_device_manager.rs
│   │   ├── [x] input_listener.rs
│   │   ├── [ ] input_manager.rs
│   │   ├── [ ] input_worker_host.rs
│   │   ├── [ ] input_worker.rs
│   │   ├── mic_activity/
│   │   │   ├── [ ] linux.rs
│   │   │   ├── [ ] macos.rs
│   │   │   └── [ ] windows.rs
│   │   ├── [ ] mic_activity.rs
│   │   ├── [ ] mod.rs
│   │   ├── [ ] native_window.rs
│   │   ├── [ ] permissions.rs
│   │   ├── [ ] protocol.rs
│   │   ├── [ ] rawinput_listener.rs
│   │   ├── [x] routes.rs
│   │   ├── [ ] single_instance_linux.rs
│   │   ├── [ ] single_instance.rs
│   │   ├── [ ] theme.rs
│   │   ├── [ ] trace.rs
│   │   ├── [ ] tray_service.rs
│   │   ├── [ ] tray.rs
│   │   ├── [ ] ui.rs
│   │   ├── [ ] window_bounds.rs
│   │   └── [ ] window_manager.rs
│   ├── [x] main.rs
│   ├── state/
│   │   ├── [x] ambiance.rs
│   │   ├── [ ] app.rs
│   │   ├── [ ] config_writer.rs
│   │   ├── [ ] config.rs
│   │   ├── [ ] keyboard.rs
│   │   ├── [ ] manifest.rs
│   │   ├── [ ] mod.rs
│   │   ├── [ ] paths.rs
│   │   ├── [ ] rodio_music.rs
│   │   ├── [ ] saved_themes.rs
│   │   ├── [ ] soundpack_library.rs
│   │   ├── [ ] soundpack.rs
│   │   └── [ ] themes.rs
│   └── utils/
│       ├── [ ] auto_startup.rs
│       ├── [ ] auto_updater.rs
│       ├── [ ] checksum.rs
│       ├── [ ] config_converter.rs
│       ├── [ ] config.rs
│       ├── [ ] constants.rs
│       ├── [ ] custom_images.rs
│       ├── [x] data.rs
│       ├── [ ] deep_link.rs
│       ├── [ ] delay.rs
│       ├── [x] legacy_migration.rs
│       ├── [ ] library_client.rs
│       ├── [ ] log_buffer.rs
│       ├── [ ] logger.rs
│       ├── [ ] look_undo.rs
│       ├── [ ] mod.rs
│       ├── [ ] mood_sounds.rs
│       ├── [ ] notice.rs
│       ├── [ ] path.rs
│       ├── [ ] platform.rs
│       ├── [ ] soundpack_installer.rs
│       ├── [ ] soundpack_validator.rs
│       ├── [x] soundpack.rs
│       ├── [ ] spacing.rs
│       ├── [ ] starter_themes.rs
│       ├── [ ] telemetry.rs
│       ├── [ ] theme_library.rs
│       ├── theme_share/
│       │   ├── fixtures/
│       │   │   ├── [ ] .gitattributes
│       │   │   └── v1/
│       │   │       ├── [ ] background-color-only.expected.json
│       │   │       ├── [ ] background-color-only.mvtheme
│       │   │       ├── [ ] built-in-plain.expected.json
│       │   │       ├── [ ] built-in-plain.mvtheme
│       │   │       ├── [ ] custom-full.expected.json
│       │   │       ├── [ ] custom-full.mvtheme
│       │   │       ├── [ ] library-rewritten.expected.json
│       │   │       ├── [ ] library-rewritten.mvtheme
│       │   │       ├── [ ] logo-colors-only.expected.json
│       │   │       ├── [ ] logo-colors-only.mvtheme
│       │   │       ├── [ ] older-empty-colors.expected.json
│       │   │       ├── [ ] older-empty-colors.mvtheme
│       │   │       ├── [ ] README.md
│       │   │       ├── [ ] unknown-fields.expected.json
│       │   │       └── [ ] unknown-fields.mvtheme
│       │   ├── [ ] preview.rs
│       │   └── [ ] wire_v1.rs
│       ├── [ ] theme_share.rs
│       ├── [ ] theme.rs
│       ├── [ ] time.rs
│       └── [ ] update_installer.rs
├── [ ] style.css
└── [ ] tailwind.config.js
```
