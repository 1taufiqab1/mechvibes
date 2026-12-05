# Audit keamanan Mechvibes

- Branch: `security/privacy-soundpack-hardening`
- Snapshot commit: `270b667d96c1c369a54722e0a99857c0f58751c4`
- Snapshot tree: `4a2ee672d283950b2e45cc0b0cba33101b16a451`
- HEAD branch saat verifikasi lanjutan (5 Desember 2026): `ea46b96bb5ac452a7543b95e2243f364f9ca6551`.
- Tree sumber HEAD dibandingkan dengan snapshot: seluruh 316 file identik berdasarkan path dan blob SHA; tidak ada file sumber/aset yang berubah, ditambah, atau dihapus. Satu-satunya file tambahan di HEAD adalah `AUDIT.md` ini.
- Tree recursive: 376 entri (316 file; 60 direktori); `truncated=false`.
- File teks/source non-biner yang berhasil diambil utuh dan SHA-nya dicocokkan: 253/253. Namun, proses batch metrik tidak mengeluarkan seluruh isi setiap `src` ke konteks dengan `text(src)`; karena itu angka ini TIDAK boleh dianggap sebagai 253 file yang telah dibaca verbatim.
- Aset biner yang tidak dibaca sebagai source text: 63; tetap ditampilkan tanpa tanda selesai.
- `[x]` menandakan file teks/source dibaca penuh dan SHA cocok; `[ ]` menandakan aset biner yang tidak ditafsirkan sebagai source.
- Tabel metrik berikut mencakup seluruh file non-biner yang dibaca. Kutipan `""` pada baris terakhir menandakan file berakhir dengan newline sehingga baris fisik setelah pemisah terakhir kosong. Tree mencantumkan semua path dan blob SHA.
- `AUDIT.md` dibuat sesudah snapshot dan tidak termasuk dalam tree dasar ini. Branch `main` tidak diperiksa.

## Temuan yang relevan untuk pengguna sehari-hari

### Catatan privasi: pemeriksaan versi berkala ke GitHub

- **Lokasi:** `src/utils/auto_updater.rs`, `src/components/update_button.rs`.
- Aplikasi menghubungi GitHub saat startup dan secara berkala untuk memeriksa versi. Request menyertakan User-Agent yang mengidentifikasi aplikasi/versinya; GitHub juga menerima alamat IP koneksi seperti pada permintaan HTTPS biasa.
- Payload pemeriksaan yang ditelusuri tidak memuat nama akun pengguna, nama perangkat, isi ketikan, rekaman audio, file lokal, atau log pengguna.
- Pemeriksaan ini **tidak mengunduh atau memasang update otomatis**. Unduhan dimulai setelah pengguna memilih aksi update di UI.
- **Dampak:** kecil, tetapi merupakan koneksi keluar otomatis dan mengungkap IP + versi aplikasi ke GitHub. Untuk pemakaian offline/statis, koneksi pemeriksaan ini dapat diblokir melalui firewall; fitur library/theme online tentu juga memerlukan jaringan.

### Catatan kondisional Linux: izin membaca perangkat input

- **Lokasi:** `src/libs/permissions.rs`, `src/libs/evdev_input_listener.rs`, `docs/deployment-guide.md`.
- Jalur Linux berbasis evdev memerlukan izin membaca `/dev/input/event*`. Bila pengguna mengikuti konfigurasi yang memberi akun akses melalui grup `input`, izin itu juga berlaku untuk proses lain di bawah akun Linux yang sama, bukan hanya Mechvibes.
- **Dampak:** izin OS yang luas untuk membaca input. Ini bukan bukti Mechvibes mengirim atau menyimpan isi ketikan dan hanya relevan pada setup Linux yang menggunakan akses raw evdev/grup tersebut.

## Pemeriksaan khusus dan kesimpulan

- Tidak ditemukan jalur aplikasi yang mengumpulkan teks ketikan atau mengirimkannya ke server. Listener memproses event tombol untuk memutar suara. Walaupun dependency `rdev` dibangun dengan feature `unstable_grab`, call site aplikasi yang diperiksa menggunakan `listen`, bukan API `grab`.
- Tidak ditemukan pengambilan atau pengiriman rekaman mikrofon. Pemeriksaan aktivitas mikrofon hanya dipakai untuk mendeteksi sesi audio pada fitur mute.
- Telemetry berada di balik compile feature `telemetry`, tidak termasuk konfigurasi default yang diperiksa, dan konfigurasi opt-in dimulai nonaktif.
- Log berjalan di buffer RAM terbatas; ekspor file dilakukan setelah pengguna memilih Export.
- Impor soundpack/theme memiliki validasi path, arsip, dan ukuran serta meminta tindakan/konfirmasi pengguna. Theme CSS dibatasi dan tidak dieksekusi sebagai program.
- Tidak ditemukan layanan jaringan lokal yang menerima koneksi dari mesin lain; IPC yang ditelusuri menggunakan mekanisme lokal pengguna.
- Tidak ditemukan kode berbahaya yang terbukti merugikan pengguna biasa dalam jalur runtime utama yang telah dibaca penuh. Ini bukan kesimpulan untuk seluruh repository karena belum semua file memenuhi bukti pembacaan verbatim.

## Batas pemeriksaan

- Pemeriksaan dilakukan secara statis. Pengambilan utuh + SHA cocok terhadap 253 file teks telah dilakukan, tetapi tidak semua isi telah dikeluarkan dan dibaca verbatim sesuai prosedur yang diminta. Tidak dilakukan eksekusi aplikasi, network capture, sandbox/dynamic testing, atau pemeriksaan binary hasil build.
- Aset biner (audio, gambar, font, dan arsip `.mvtheme`) tidak dibaca byte-per-byte atau dipindai malware; karena itu tetap `[ ]` dan tidak dianggap lulus audit source.
- Kode server di luar repositori dan perilaku layanan GitHub tidak diaudit.

## Catatan metrik pembacaan file

| Path | Baris | Karakter (`src.length`) | Kutipan baris terakhir |
|---|---:|---:|---|
| `src/libs/permissions.rs` | 1060 | 39484 | `}` |
| `src/utils/telemetry.rs` | 445 | 15802 | `}` |
| `src/utils/logger.rs` | 111 | 3795 | `}` |
| `src/libs/input_listener.rs` | 380 | 15847 | `}` |
| `src/libs/mic_activity.rs` | 107 | 3724 | `}` |
| `src/main.rs` | 413 | 17395 | `}` |
| `src/state/config_writer.rs` | 613 | 23989 | `}` |
| `src/state/config.rs` | 1262 | 54211 | `}` |
| `src/libs/evdev_input_listener.rs` | 802 | 30189 | `}` |
| `src/libs/rawinput_listener.rs` | 980 | 34726 | `}` |
| `src/libs/input_worker_host.rs` | 801 | 28933 | `}` |
| `src/libs/input_worker.rs` | 114 | 4719 | `}` |
| `src/libs/focused_input_listener.rs` | 267 | 8796 | `}` |
| `src/libs/mic_activity/linux.rs` | 275 | 9559 | `}` |
| `src/libs/mic_activity/macos.rs` | 189 | 6437 | `}` |
| `src/libs/mic_activity/windows.rs` | 87 | 3362 | `}` |
| `src/libs/bootstrap.rs` | 350 | 14891 | `}` |
| `src/utils/soundpack_validator.rs` | 943 | 34809 | `}` |
| `src/utils/soundpack_installer.rs` | 1103 | 40802 | `}` |
| `src/libs/audio/soundpack_loader.rs` | 1368 | 54327 | `}` |
| `src/bin/pack_convert.rs` | 621 | 23687 | `}` |
| `src/components/ui/soundpack_import_modal.rs` | 426 | 19839 | `}` |
| `src/utils/library_client.rs` | 407 | 15980 | `}` |
| `src/utils/auto_updater.rs` | 1503 | 61498 | `}` |
| `src/utils/update_installer.rs` | 626 | 24350 | `}` |
| `src/utils/auto_startup.rs` | 447 | 16653 | `}` |
| `src/utils/theme_library.rs` | 2070 | 71471 | `}` |
| `src/utils/theme_share.rs` | 3249 | 118693 | `}` |
| `src/utils/custom_images.rs` | 1054 | 39434 | `}` |
| `src/utils/deep_link.rs` | 687 | 24361 | `}` |
| `src/libs/audio/engine.rs` | 1239 | 45833 | `}` |
| `src/state/ambiance.rs` | 1073 | 39550 | `}` |
| `src/utils/mood_sounds.rs` | 315 | 11351 | `}` |
| `src/utils/log_buffer.rs` | 1023 | 35891 | `}` |
| `assets/style.css` | 6117 | 192572 | `}` |
| `pnpm-lock.yaml` | 1102 | 36721 | `  yallist@5.0.0: {}` |

| `.githooks/pre-commit` | 11 | 425 | `""` |
| `.githooks/pre-push` | 11 | 415 | `""` |
| `.github/actions/linux-system-deps/action.yml` | 31 | 1206 | `""` |
| `.github/workflows/announce-release.yml` | 153 | 7943 | `""` |
| `.github/workflows/ci.yml` | 392 | 18456 | `""` |
| `.github/workflows/winget.yml` | 41 | 1666 | `""` |
| `.gitignore` | 54 | 1120 | `".vs/"` |
| `.mise.toml` | 6 | 258 | `""` |
| `.prettierrc.json` | 11 | 200 | `""` |
| `.repomixignore` | 22 | 209 | `".venv/*"` |
| `AppImageBuilder.yml` | 50 | 1206 | `""` |
| `assets/app.manifest` | 35 | 1433 | `""` |
| `assets/starter-themes/.gitattributes` | 2 | 79 | `""` |
| `assets/starter-themes/CREDITS.md` | 21 | 1324 | `""` |
| `build.rs` | 166 | 5993 | `""` |
| `Cargo.lock` | 8096 | 198397 | `""` |

| `Cargo.lock.backup` | 8105 | 198617 | `""` |
| `Cargo.toml` | 200 | 7309 | `""` |
| `CHANGELOG.md` | 470 | 60884 | `""` |
| `CLAUDE.md` | 44 | 2132 | `"**IMPORTANT:** *MUST READ* and *MUST COMPLY* all *INSTRUCTIONS* in project \`./CLAUDE.md\`, especially *WORKFLOWS* section is *CRITICALLY IMPORTANT*, this rule is *MANDATORY. NON-NEGOTIABLE. NO EXCEPTIONS. MUST REMEMBER AT ALL TIMES!!!*"` |
| `Dioxus.toml` | 43 | 1264 | `""` |
| `docs/260731-input-audio-refactor-plan.md` | 158 | 10290 | `""` |
| `docs/codebase-summary.md` | 561 | 28647 | `""` |
| `docs/deployment-guide.md` | 247 | 31992 | `""` |
| `docs/soundpack-config-v2.md` | 630 | 24935 | `""` |
| `docs/soundpack-config-v2.schema.json` | 92 | 3563 | `""` |
| `docs/system-architecture.md` | 498 | 33044 | `""` |
| `docs/theme-file-format.md` | 154 | 15792 | `""` |
| `installer/windows/mechvibes-setup.iss` | 334 | 14860 | `""` |
| `LICENSE` | 21 | 1067 | `""` |
| `mechvibes.desktop` | 13 | 344 | `""` |
| `package.json` | 9 | 342 | `""` |

| `packaging/linux/mechvibes.xml` | 18 | 858 | `""` |
| `patches/rdev/.cargo_vcs_info.json` | 6 | 94 | `"}"` |
| `patches/rdev/.cargo-ok` | 1 | 7 | `"{\"v\":1}"` |
| `patches/rdev/.github/workflows/rust.yml` | 48 | 1467 | `""` |
| `patches/rdev/.gitignore` | 2 | 19 | `""` |
| `patches/rdev/Cargo.toml` | 129 | 2830 | `""` |
| `patches/rdev/Cargo.toml.orig` | 64 | 1951 | `""` |
| `patches/rdev/examples/channel.rs` | 22 | 560 | `""` |
| `patches/rdev/examples/display.rs` | 6 | 129 | `""` |
| `patches/rdev/examples/grab.rs` | 19 | 428 | `""` |
| `patches/rdev/examples/keyboard_state.rs` | 18 | 734 | `""` |
| `patches/rdev/examples/listen.rs` | 12 | 226 | `""` |
| `patches/rdev/examples/serialize.rs` | 18 | 513 | `""` |
| `patches/rdev/examples/simulate.rs` | 28 | 794 | `""` |
| `patches/rdev/examples/tokio_channel.rs` | 22 | 552 | `""` |
| `patches/rdev/LICENSE` | 21 | 1070 | `""` |

| `patches/rdev/README.md` | 220 | 7834 | `""` |
| `patches/rdev/README.tpl` | 8 | 235 | `""` |
| `patches/rdev/rustfmt.toml` | 1 | 16 | `"edition = \"2018\""` |
| `patches/rdev/src/lib.rs` | 410 | 14526 | `""` |
| `patches/rdev/src/linux/common.rs` | 138 | 4013 | `""` |
| `patches/rdev/src/linux/display.rs` | 7 | 249 | `""` |
| `patches/rdev/src/linux/grab.rs` | 529 | 17030 | `""` |
| `patches/rdev/src/linux/keyboard.rs` | 269 | 8001 | `""` |
| `patches/rdev/src/linux/keycodes.rs` | 149 | 2749 | `""` |
| `patches/rdev/src/linux/listen.rs` | 114 | 3567 | `""` |
| `patches/rdev/src/linux/mod.rs` | 18 | 397 | `""` |
| `patches/rdev/src/linux/simulate.rs` | 99 | 3653 | `""` |
| `patches/rdev/src/macos/common.rs` | 152 | 5519 | `""` |
| `patches/rdev/src/macos/display.rs` | 7 | 216 | `""` |
| `patches/rdev/src/macos/grab.rs` | 65 | 2012 | `""` |
| `patches/rdev/src/macos/keyboard.rs` | 232 | 7858 | `""` |

| `patches/rdev/src/macos/keycodes.rs` | 267 | 8140 | `""` |
| `patches/rdev/src/macos/listen.rs` | 65 | 1974 | `""` |
| `patches/rdev/src/macos/mod.rs` | 15 | 359 | `""` |
| `patches/rdev/src/macos/simulate.rs` | 97 | 3262 | `""` |
| `patches/rdev/src/rdev.rs` | 291 | 7224 | `""` |
| `patches/rdev/src/windows/common.rs` | 131 | 4867 | `""` |
| `patches/rdev/src/windows/display.rs` | 17 | 501 | `""` |
| `patches/rdev/src/windows/grab.rs` | 76 | 2912 | `""` |
| `patches/rdev/src/windows/keyboard.rs` | 175 | 5999 | `""` |
| `patches/rdev/src/windows/keycodes.rs` | 152 | 3044 | `""` |
| `patches/rdev/src/windows/listen.rs` | 72 | 2451 | `""` |
| `patches/rdev/src/windows/mod.rs` | 17 | 391 | `""` |
| `patches/rdev/src/windows/simulate.rs` | 133 | 4661 | `""` |
| `patches/rdev/tests/grab.rs` | 72 | 2236 | `""` |
| `patches/rdev/tests/listen_and_simulate.rs` | 74 | 2197 | `""` |
| `pnpm-workspace.yaml` | 2 | 51 | `""` |

| `postcss.config.js` | 5 | 70 | `""` |
| `README-macos.txt` | 110 | 3886 | `""` |
| `README.md` | 279 | 17321 | `""` |
| `scripts/build-linux-appimage.sh` | 351 | 16629 | `""` |
| `scripts/build-macos-app.sh` | 272 | 11222 | `""` |
| `scripts/build-windows-installer.ps1` | 236 | 9588 | `""` |
| `scripts/bump-version.ps1` | 148 | 5674 | `""` |
| `scripts/ci-check.sh` | 38 | 1420 | `""` |
| `scripts/extract-changelog.ps1` | 67 | 2129 | `""` |
| `scripts/lib/common.sh` | 141 | 5137 | `""` |
| `soundpacks/keyboard/cherrymx-black-abs/config.json` | 641 | 14942 | `""` |
| `soundpacks/keyboard/cherrymx-black-pbt/config.json` | 641 | 14922 | `""` |
| `soundpacks/keyboard/cherrymx-blue-abs/config.json` | 641 | 14927 | `""` |
| `soundpacks/keyboard/cherrymx-blue-pbt/config.json` | 641 | 14931 | `""` |
| `soundpacks/keyboard/cherrymx-brown-abs/config.json` | 641 | 14914 | `""` |
| `soundpacks/keyboard/cherrymx-brown-pbt/config.json` | 641 | 14923 | `""` |

| `soundpacks/keyboard/cherrymx-red-abs/config.json` | 641 | 14928 | `""` |
| `soundpacks/keyboard/eg-crystal-purple/config.json` | 640 | 14778 | `""` |
| `soundpacks/keyboard/eg-oreo-classic/config.json` | 852 | 17209 | `"}"` |
| `soundpacks/keyboard/eg-oreo/config.json` | 641 | 14760 | `""` |
| `soundpacks/keyboard/topre-purple-hybrid-pbt/config.json` | 641 | 14987 | `""` |
| `soundpacks/mouse/chat/config.json` | 28 | 624 | `""` |
| `soundpacks/mouse/ping/config.json` | 28 | 624 | `""` |
| `soundpacks/mouse/vibrate/config.json` | 28 | 633 | `""` |
| `soundpacks/mouse/wooden/config.json` | 28 | 632 | `""` |
| `src/build_support/old_webkit_colors.rs` | 192 | 6635 | `""` |
| `src/components/app_info.rs` | 118 | 3789 | `""` |
| `src/components/customize/background_tab.rs` | 92 | 3342 | `""` |
| `src/components/customize/colors_editor_modal.rs` | 261 | 9013 | `""` |
| `src/components/customize/colors_tab.rs` | 226 | 9445 | `""` |
| `src/components/customize/current_theme_row.rs` | 108 | 4167 | `""` |
| `src/components/customize/customize_tabs.rs` | 64 | 1927 | `""` |

| `src/components/customize/logo_tab.rs` | 171 | 6733 | `""` |
| `src/components/customize/look_editor.rs` | 651 | 23989 | `""` |
| `src/components/customize/mod.rs` | 18 | 486 | `""` |
| `src/components/customize/part_panel.rs` | 155 | 4713 | `""` |
| `src/components/customize/rename_modal.rs` | 99 | 3084 | `""` |
| `src/components/customize/theme_card.rs` | 329 | 12054 | `""` |
| `src/components/customize/themes_tab.rs` | 343 | 12528 | `""` |
| `src/components/debug_log_viewer.rs` | 125 | 5419 | `""` |
| `src/components/device_selector.rs` | 658 | 28824 | `""` |
| `src/components/dock.rs` | 72 | 2828 | `""` |
| `src/components/header.rs` | 259 | 9304 | `""` |
| `src/components/logo.rs` | 229 | 9357 | `""` |
| `src/components/mod.rs` | 14 | 276 | `""` |
| `src/components/pages/customize.rs` | 41 | 1131 | `""` |
| `src/components/pages/home.rs` | 203 | 8696 | `""` |
| `src/components/pages/mod.rs` | 11 | 232 | `""` |

| `src/components/pages/mood.rs` | 395 | 16500 | `""` |
| `src/components/pages/settings.rs` | 425 | 19541 | `""` |
| `src/components/pages/soundpacks.rs` | 148 | 5307 | `""` |
| `src/components/soundpack_selector.rs` | 482 | 19364 | `""` |
| `src/components/theme_share.rs` | 265 | 9679 | `""` |
| `src/components/titlebar.rs` | 87 | 3037 | `""` |
| `src/components/ui/collapse.rs` | 132 | 5291 | `""` |
| `src/components/ui/color_picker.rs` | 465 | 14159 | `""` |
| `src/components/ui/confirm_delete_modal.rs` | 58 | 2013 | `""` |
| `src/components/ui/confirm_modal.rs` | 30 | 987 | `""` |
| `src/components/ui/fill_field.rs` | 64 | 2179 | `""` |
| `src/components/ui/image_picker.rs` | 77 | 3928 | `""` |
| `src/components/ui/library_install_modal.rs` | 261 | 10174 | `""` |
| `src/components/ui/mod.rs` | 33 | 1002 | `""` |
| `src/components/ui/pack_cover.rs` | 106 | 3858 | `""` |
| `src/components/ui/page_header.rs` | 31 | 847 | `""` |

| `src/components/ui/popover_dropdown.rs` | 0 | 0 | `""` |
| `src/components/ui/progress_step.rs` | 101 | 3340 | `""` |
| `src/components/ui/soundpack_manager.rs` | 227 | 10596 | `""` |
| `src/components/ui/soundpack_table.rs` | 468 | 17886 | `""` |
| `src/components/ui/theme_import_modal.rs` | 707 | 26587 | `""` |
| `src/components/ui/toast.rs` | 104 | 3940 | `""` |
| `src/components/ui/toggler.rs` | 58 | 1741 | `""` |
| `src/components/update_button.rs` | 192 | 7399 | `""` |
| `src/components/volume_slider.rs` | 179 | 6233 | `""` |
| `src/components/window_controller.rs` | 487 | 22523 | `""` |
| `src/libs/audio/audio_context.rs` | 125 | 4479 | `""` |
| `src/libs/audio/mod.rs` | 8 | 267 | `""` |
| `src/libs/audio/resampler.rs` | 223 | 7799 | `""` |
| `src/libs/cli_args.rs` | 273 | 9533 | `""` |
| `src/libs/console_attach.rs` | 164 | 6760 | `""` |
| `src/libs/device_manager.rs` | 524 | 19564 | `""` |

| `src/libs/file_server.rs` | 0 | 0 | `""` |
| `src/libs/headless.rs` | 389 | 14800 | `""` |
| `src/libs/input_device_manager.rs` | 543 | 19101 | `""` |
| `src/libs/input_manager.rs` | 42 | 1868 | `""` |
| `src/libs/mod.rs` | 50 | 1299 | `""` |
| `src/libs/native_window.rs` | 200 | 7912 | `""` |
| `src/libs/protocol.rs` | 306 | 11197 | `""` |
| `src/libs/routes.rs` | 445 | 15978 | `""` |
| `src/libs/single_instance_linux.rs` | 156 | 5668 | `""` |
| `src/libs/single_instance.rs` | 580 | 22806 | `""` |
| `src/libs/theme.rs` | 94 | 2183 | `""` |
| `src/libs/trace.rs` | 57 | 1365 | `""` |
| `src/libs/tray_service.rs` | 49 | 1418 | `""` |
| `src/libs/tray.rs` | 639 | 24160 | `""` |
| `src/libs/ui.rs` | 642 | 28468 | `""` |
| `src/libs/window_bounds.rs` | 424 | 17340 | `""` |

| `src/libs/window_manager.rs` | 78 | 2563 | `""` |
| `src/state/app.rs` | 190 | 6596 | `""` |
| `src/state/keyboard.rs` | 23 | 686 | `""` |
| `src/state/manifest.rs` | 145 | 5025 | `""` |
| `src/state/mod.rs` | 11 | 205 | `""` |
| `src/state/paths.rs` | 1655 | 66530 | `""` |
| `src/state/rodio_music.rs` | 0 | 0 | `""` |
| `src/state/saved_themes.rs` | 1152 | 41988 | `""` |
| `src/state/soundpack_library.rs` | 270 | 9413 | `""` |
| `src/state/soundpack.rs` | 447 | 15554 | `""` |
| `src/state/themes.rs` | 437 | 16032 | `""` |
| `src/utils/checksum.rs` | 46 | 1109 | `""` |
| `src/utils/config_converter.rs` | 1958 | 82538 | `""` |
| `src/utils/config.rs` | 323 | 12765 | `""` |
| `src/utils/constants.rs` | 34 | 1358 | `""` |
| `src/utils/data.rs` | 77 | 3085 | `""` |

| `src/utils/delay.rs` | 14 | 402 | `""` |
| `src/utils/legacy_migration.rs` | 469 | 17578 | `""` |
| `src/utils/look_undo.rs` | 187 | 7029 | `""` |
| `src/utils/mod.rs` | 29 | 586 | `""` |
| `src/utils/notice.rs` | 101 | 3151 | `""` |
| `src/utils/path.rs` | 100 | 3231 | `""` |
| `src/utils/platform.rs` | 41 | 1057 | `""` |
| `src/utils/soundpack.rs` | 259 | 11289 | `""` |
| `src/utils/spacing.rs` | 21 | 566 | `""` |
| `src/utils/starter_themes.rs` | 363 | 11858 | `""` |
| `src/utils/theme_share/fixtures/.gitattributes` | 3 | 107 | `""` |
| `src/utils/theme_share/fixtures/v1/background-color-only.expected.json` | 79 | 2153 | `""` |
| `src/utils/theme_share/fixtures/v1/built-in-plain.expected.json` | 66 | 1737 | `""` |
| `src/utils/theme_share/fixtures/v1/custom-full.expected.json` | 106 | 5020 | `""` |
| `src/utils/theme_share/fixtures/v1/library-rewritten.expected.json` | 105 | 3100 | `""` |
| `src/utils/theme_share/fixtures/v1/logo-colors-only.expected.json` | 89 | 2556 | `""` |

| `src/utils/theme_share/fixtures/v1/older-empty-colors.expected.json` | 98 | 2929 | `""` |
| `src/utils/theme_share/fixtures/v1/README.md` | 56 | 5143 | `""` |
| `src/utils/theme_share/fixtures/v1/unknown-fields.expected.json` | 102 | 2936 | `""` |
| `src/utils/theme_share/preview.rs` | 385 | 13521 | `""` |
| `src/utils/theme_share/wire_v1.rs` | 234 | 8025 | `""` |
| `src/utils/theme.rs` | 141 | 4776 | `""` |
| `src/utils/time.rs` | 58 | 1679 | `""` |
| `style.css` | 20 | 251 | `""` |
| `tailwind.config.js` | 21 | 436 | `""` |

## Tree lengkap pada snapshot branch

```text
mechvibes/
├── .githooks/
│   ├── [ ] pre-commit (425 bytes; blob c6c98ce2570279db249a07ce694be3e2f9e4e316)
│   └── [ ] pre-push (415 bytes; blob f26cb42d2cc64e4765b50003b4f0719999c3e9b8)
├── .github/
│   ├── actions/
│   │   └── linux-system-deps/
│   │       └── [ ] action.yml (1206 bytes; blob f5883575d1cf8f0e5bcce1b16808a834c097aab2)
│   └── workflows/
│       ├── [ ] announce-release.yml (7953 bytes; blob 069966ed17bbe6a7073ef67adabea60661ce7e3d)
│       ├── [ ] ci.yml (18460 bytes; blob 2bfa022929e077ec78f164849305950c7361d169)
│       └── [ ] winget.yml (1666 bytes; blob 4d86f78f9c6b768dfc14a1e375e75dd580eea4f2)
├── [ ] .gitignore (1120 bytes; blob 764458393bd137000a351db17d7d9f86919bee02)
├── [ ] .mise.toml (258 bytes; blob 02dd2f5258c431f769e2dd6f5ea49a871d25df48)
├── [ ] .prettierrc.json (200 bytes; blob 4535de704799b4815ecc08d9286d2ab314195667)
├── [ ] .repomixignore (209 bytes; blob 9056cff8ca06a7d9acb47cc8bbd01753a99b61bd)
├── [ ] AppImageBuilder.yml (1206 bytes; blob 43c2510707f81a7c60676fb3e2617295e7bf40f9)
├── [ ] CHANGELOG.md (60922 bytes; blob 6f57227b8239f4912f5a4661a193a2e6bf6f4cfa)
├── [ ] CLAUDE.md (2217 bytes; blob e215bc5a8afe983f082732347c453383df43cd7c)
├── [ ] Cargo.lock (198397 bytes; blob 9d28de8971c25248275c0751500540544f950ba9)
├── [ ] Cargo.lock.backup (198617 bytes; blob 80e1780b3146e2a69a2eaed8232cbd64dd8f4eef)
├── [ ] Cargo.toml (7321 bytes; blob f3f58d959a3a30bd7a7ce5cb731f65c1b10d1dad)
├── [ ] Dioxus.toml (1264 bytes; blob 8d167a59706eff1172e203bd660517273f7fe443)
├── [ ] LICENSE (1071 bytes; blob 6a58ce5e60514f44e4767b86f30492a38d851fc0)
├── [ ] README-macos.txt (3886 bytes; blob 1cee6736fd1ee7b16484908c85caa1e795e7e22e)
├── [ ] README.md (17337 bytes; blob 449f94c72d0106ce4ce500c2bb1758c8d786d0f9)
├── assets/
│   ├── [ ] app.manifest (1433 bytes; blob f4ae792894eede9df54ebcc06b71dd06ceb635e4)
│   ├── [ ] favicon.ico (154096 bytes; blob 47cd640a7529f8e89c3dc5861469cdb080623615)
│   ├── fonts/
│   │   ├── [ ] Lato-Black.ttf (69500 bytes; blob 4340502d93c09da91560c862cabf3f6055704149)
│   │   ├── [ ] Lato-BlackItalic.ttf (72000 bytes; blob 4df1555e6f982bdefe51bb08f91494d7801cf0f0)
│   │   ├── [ ] Lato-Bold.ttf (73332 bytes; blob 016068b486e1bd1d73743185c2752b7b1b843701)
│   │   ├── [ ] Lato-BoldItalic.ttf (77732 bytes; blob a05d50320511f7ecb6076343707068c68d189981)
│   │   ├── [ ] Lato-Italic.ttf (75792 bytes; blob 0d0f69ea0399fa45ad6e5791dc402fedf3a1a151)
│   │   ├── [ ] Lato-Light.ttf (77208 bytes; blob dfa72ce808fbb783042da88ce1bae5d9adb54fb6)
│   │   ├── [ ] Lato-LightItalic.ttf (49080 bytes; blob 12f2b6c7d1475fe5a3506b8517f0cba76814f82c)
│   │   ├── [ ] Lato-Regular.ttf (75152 bytes; blob bb2e8875a993f9c7d9e45d0eeffa839550cc6287)
│   │   ├── [ ] Lato-Thin.ttf (69976 bytes; blob ba58da1a13d2259ee2d585d4d3cbd7657c03dabd)
│   │   └── [ ] Lato-ThinItalic.ttf (48864 bytes; blob 4d82766d190747a5d5438d288f936f5114764759)
│   ├── [ ] icon.ico (154096 bytes; blob 47cd640a7529f8e89c3dc5861469cdb080623615)
│   ├── [ ] icon.png (278201 bytes; blob 57f187669023bd48dc86bb467e1c6356be54307b)
│   ├── sounds/
│   │   ├── [ ] chatter.mp3 (1132800 bytes; blob 70a8c76626f3eb5dc2629a112cf3fb9372962fd9)
│   │   ├── [ ] cricket.mp3 (444395 bytes; blob 7c73bc0842161aa28a0f72052415be7b3e527abc)
│   │   ├── [ ] fire.mp3 (1791599 bytes; blob 155df3eb7a14d7db56b8cbebd03d788ffcb56bf7)
│   │   ├── [ ] forest.mp3 (5111726 bytes; blob 15483d045752260cd3807dc80f1f32f73b5524fb)
│   │   ├── [ ] ocean.mp3 (436841 bytes; blob 8f7b453074058206b35b73bfdbb6c5eb101d27c7)
│   │   ├── [ ] rain.mp3 (1375588 bytes; blob 253f5f199b6d6276b3ec068c8b8b661765b305c4)
│   │   ├── [ ] river.mp3 (1609487 bytes; blob f51940b0a454aa746bad172f2d0de68e2aa8d189)
│   │   ├── [ ] stream.mp3 (2245487 bytes; blob 3823ecc41b35056acbcd9eec57e8cca3c89e205d)
│   │   ├── [ ] thunderstorm.mp3 (2024749 bytes; blob bf1bd9fe8143e5f64d17c8a498ca37689611fead)
│   │   └── [ ] wind.mp3 (10560992 bytes; blob 4393ca8244b95e0f9277897b4c7abb0f7615afd5)
│   ├── starter-themes/
│   │   ├── [ ] .gitattributes (79 bytes; blob d3622ccc0ec74e9302eb363c2367ee6f57b7e074)
│   │   ├── [ ] CREDITS.md (1324 bytes; blob a9632accbc1acbd3a5c1378c99ce94b9c7d79421)
│   │   ├── [ ] midnight-blue.mvtheme (607 bytes; blob f13e76d172f44f4103b81da33ab0f1daf3dea961)
│   │   ├── [ ] rainy-cafe.mvtheme (591 bytes; blob 01db6111b176c28eae4ea351b7fab439b3b3eeaa)
│   │   ├── [ ] retro-beige.mvtheme (596 bytes; blob af6f229e2733c7c98a3dce3c59089414bbdd095d)
│   │   └── [ ] rgb-night.mvtheme (599 bytes; blob 37520d36587020cc41285166f88ba6a331c62512)
│   ├── [ ] style.css (192589 bytes; blob 3a8f65dde592d113350a508c638912f88f593b26)
│   └── [ ] theme-file.ico (42615 bytes; blob 6698e182e73a88591f0c9c7f772c84f5861900d0)
├── [ ] build.rs (5993 bytes; blob 855584f70f1c71de46149263dee6c36012e45a55)
├── docs/
│   ├── [ ] 260731-input-audio-refactor-plan.md (11706 bytes; blob 0828667bbe883c6014865167836309f185560fcd)
│   ├── [ ] codebase-summary.md (30129 bytes; blob 8a42b26783c7aa49c1d7be7c9addb73211acabd9)
│   ├── [ ] deployment-guide.md (32060 bytes; blob da902b0f9114c9140b9243ac6d02b9022775c87f)
│   ├── images/
│   │   └── [ ] cover.webp (346448 bytes; blob e303b830d82517467b27d9b2f667a5e1edf5fcd6)
│   ├── [ ] soundpack-config-v2.md (24993 bytes; blob bf5c51ee025fab870b5adc5df13578092616e178)
│   ├── [ ] soundpack-config-v2.schema.json (3563 bytes; blob 23beb2547d1be8d43a7673ee8ea2e47bbca60952)
│   ├── [ ] system-architecture.md (34375 bytes; blob 20bf9bb1344d2d73722da8c31550aac7b46c0e5c)
│   └── [ ] theme-file-format.md (15816 bytes; blob 10fd7091a2fd6f7e9f9512c54305c64f06f62b9b)
├── [ ] favicon.ico (154096 bytes; blob 47cd640a7529f8e89c3dc5861469cdb080623615)
├── installer/
│   └── windows/
│       └── [ ] mechvibes-setup.iss (14860 bytes; blob 01688c277de9cd3111696c0e76e049cd81f4d782)
├── [ ] mechvibes.desktop (344 bytes; blob 2b284c54d29856337ddca3d7e78b93a1ca86b3f9)
├── [ ] package.json (342 bytes; blob 8f458c4461f863172ecf2d82ef53782424d7deee)
├── packaging/
│   └── linux/
│       ├── [ ] application-x-mechvibes-theme.png (24326 bytes; blob dbb1638f163881da808777579d15e236a52e4c51)
│       └── [ ] mechvibes.xml (858 bytes; blob d23d3b73eadbbb15188cae2042e713842d6aafd5)
├── patches/
│   └── rdev/
│       ├── [ ] .cargo-ok (7 bytes; blob 5f8b795830acbab5961c1a28c76a7916c9631493)
│       ├── [ ] .cargo_vcs_info.json (94 bytes; blob 8ce445076b096b7076c93d82defce62f22a6d37c)
│       ├── .github/
│       │   └── workflows/
│       │       └── [ ] rust.yml (1467 bytes; blob ec1b99476f7f574aea906513c9f130bf633191ac)
│       ├── [ ] .gitignore (19 bytes; blob 96ef6c0b944e24fc22f51f18136cd62ffd5b0b8f)
│       ├── [ ] Cargo.toml (2830 bytes; blob ad334d1b8bc8af02bdf620b2baa1737e2d518069)
│       ├── [ ] Cargo.toml.orig (1951 bytes; blob 6f37864028907da1db6aa743ce225f4289653b90)
│       ├── [ ] LICENSE (1070 bytes; blob 5be113824f99a51876c9415352e7f7bb4c8d319b)
│       ├── [ ] README.md (7834 bytes; blob e24723625256660ed4d64cde65b113a2e80813b8)
│       ├── [ ] README.tpl (235 bytes; blob 9f9061ed04618b1921f92d031dcbd7f6e21f55b7)
│       ├── examples/
│       │   ├── [ ] channel.rs (560 bytes; blob 5f7158acd52f90d1d8988601012ebbb0449f184e)
│       │   ├── [ ] display.rs (129 bytes; blob b51848a41ffd8a11e3fec827b8898db00f2f72bb)
│       │   ├── [ ] grab.rs (428 bytes; blob 6f7f04ad361a6840ef46e99f1f1da6189e5286ad)
│       │   ├── [ ] keyboard_state.rs (734 bytes; blob 833eee9636d75fb64b06250b6fe36ecb8c4105bc)
│       │   ├── [ ] listen.rs (226 bytes; blob 378529475251a10126b682af0a71821e5d99d452)
│       │   ├── [ ] serialize.rs (513 bytes; blob 800fcebf2f381345035c0d1a4d6ac6cebf405498)
│       │   ├── [ ] simulate.rs (794 bytes; blob 1f50f042de940b4beb0532deb188b746ac7e1a2c)
│       │   └── [ ] tokio_channel.rs (552 bytes; blob 57b29cf8e8bd45752ed8e73d49eb4140799150fe)
│       ├── [ ] rustfmt.toml (16 bytes; blob c51666e8f4d24175dd874d832718c5e56be8e193)
│       ├── src/
│       │   ├── [ ] lib.rs (14527 bytes; blob 4aee56d08888fb0c5a746dbc122df17dff888292)
│       │   ├── linux/
│       │   │   ├── [ ] common.rs (4013 bytes; blob 94ecbb998aa39e44de334a67ab742c4e34563cd3)
│       │   │   ├── [ ] display.rs (249 bytes; blob d50e91f70772b5877625c6ba7abc5ebfe8f8cf03)
│       │   │   ├── [ ] grab.rs (17030 bytes; blob 7ced7d2aa4b240a6237fabe7cce95f625c374c18)
│       │   │   ├── [ ] keyboard.rs (8001 bytes; blob 0ac7181e97dad592eaf1a7461f81da41917a2009)
│       │   │   ├── [ ] keycodes.rs (2749 bytes; blob 85adecf3fd4eb8725df07ca76f23bccf2256cd78)
│       │   │   ├── [ ] listen.rs (3567 bytes; blob dac0cd82a9df69cbf618ed0644c95f5b7cb618d6)
│       │   │   ├── [ ] mod.rs (397 bytes; blob bf073fa894962c73ef2bda88728d4b0f4b52501c)
│       │   │   └── [ ] simulate.rs (3653 bytes; blob 8fa3b539c07fcb7f36ea7c00a0d991400eea18c5)
│       │   ├── macos/
│       │   │   ├── [ ] common.rs (5519 bytes; blob 16c0371042d88480bd8663dd1ea3cf85936eea91)
│       │   │   ├── [ ] display.rs (216 bytes; blob 00dc66c4e158535882364437b2277ae05fec26da)
│       │   │   ├── [ ] grab.rs (2012 bytes; blob dd8de0fd13a92c511571f4c375b5461fd4b999ab)
│       │   │   ├── [ ] keyboard.rs (7862 bytes; blob 2a92f18ff1f6ce8185e9109ed424a3faf2edf10d)
│       │   │   ├── [ ] keycodes.rs (8140 bytes; blob eeb6f98ed9ca7ac25ef1093fc3c41f258e5a6db4)
│       │   │   ├── [ ] listen.rs (1974 bytes; blob 611ea8cccef4e3c1121c13d472e422bcbdaff6cb)
│       │   │   ├── [ ] mod.rs (359 bytes; blob 43ce23fb7e57900f2036f7007dc6d516e4fa9726)
│       │   │   └── [ ] simulate.rs (3262 bytes; blob 6242e19564d1d79efe04614c1bc9ef920d787a19)
│       │   ├── [ ] rdev.rs (7224 bytes; blob 277be3b052b54bac41b32224a6d6d09f446fe219)
│       │   └── windows/
│       │       ├── [ ] common.rs (4867 bytes; blob 1e94d7e12f22526f7d26bedc727586f64f779627)
│       │       ├── [ ] display.rs (501 bytes; blob c7db82f675cf648b78f575eebee9c8f6bdebac1a)
│       │       ├── [ ] grab.rs (2912 bytes; blob 7a53abf2fde771ced907bcf9244e771ed83bbb76)
│       │       ├── [ ] keyboard.rs (5999 bytes; blob 7eeb2753980ea66f6662e96ee8dd4dd9573fd8e2)
│       │       ├── [ ] keycodes.rs (3044 bytes; blob c3707f768b9aa795217d0fb4d60cf0a6fc3798cb)
│       │       ├── [ ] listen.rs (2451 bytes; blob b8bbe9af8a3c50d4312803fb534bcb6f17bdd11a)
│       │       ├── [ ] mod.rs (391 bytes; blob 8ef404f393e2267a5d9c01437f6eb44d8865e666)
│       │       └── [ ] simulate.rs (4661 bytes; blob cd62e2204c02cb49a0f3c95de6a17bdc59376133)
│       └── tests/
│           ├── [ ] grab.rs (2236 bytes; blob a3fad1e8f681e79009a6edff1cf12de330487baa)
│           └── [ ] listen_and_simulate.rs (2197 bytes; blob 03b9809d05d2e330aa0f2490e34dce48dde1df76)
├── [ ] pnpm-lock.yaml (36721 bytes; blob c6a6bc4d991502284eb7076ce414710c46a51c49)
├── [ ] pnpm-workspace.yaml (51 bytes; blob da497ac91e253d556209cc45e1ea779e7f804ad9)
├── [ ] postcss.config.js (70 bytes; blob 9efd25b0b43ba9452392e5ea87041bfcb62ca51b)
├── scripts/
│   ├── [ ] build-linux-appimage.sh (16629 bytes; blob 82b3ea0c0ace7b83a2299d41503a37d6a0269d1d)
│   ├── [ ] build-macos-app.sh (11222 bytes; blob ad0816ac572790f75e1c13042b633057b6806292)
│   ├── [ ] build-windows-installer.ps1 (9588 bytes; blob 8333e721ce8c9af05132e579ece9955d24f32a5d)
│   ├── [ ] bump-version.ps1 (5674 bytes; blob a8c94f10487401b8df44821465ea1882d309b86e)
│   ├── [ ] ci-check.sh (1420 bytes; blob e58296bc587c65263c18e5fa5b0c443109186c6d)
│   ├── [ ] extract-changelog.ps1 (2129 bytes; blob b8b13f621cc0dd059cc8d13d47070deea6fc3867)
│   └── lib/
│       └── [ ] common.sh (5137 bytes; blob 4c71855c82f0d7a93dfabf6eca540df02cbb578f)
├── soundpacks/
│   ├── keyboard/
│   │   ├── cherrymx-black-abs/
│   │   │   ├── [ ] black.jpg (194259 bytes; blob 1e2fbfd60f63143c53b5dd512644e7756c773b4a)
│   │   │   ├── [ ] config.json (14942 bytes; blob 240c46b782a8cccbf457245c8c0486a5f7897e3a)
│   │   │   └── [ ] sound.ogg (2661746 bytes; blob 2318e11de85a263be0b2db82382937e4effbe0ba)
│   │   ├── cherrymx-black-pbt/
│   │   │   ├── [ ] black.jpg (194259 bytes; blob 1e2fbfd60f63143c53b5dd512644e7756c773b4a)
│   │   │   ├── [ ] config.json (14922 bytes; blob 156b9dd159d6cb3c4bb638ca7f891d06b476a8fc)
│   │   │   └── [ ] sound.ogg (1978897 bytes; blob d1ca80144a0613d89ab3a68290aed514d1509aca)
│   │   ├── cherrymx-blue-abs/
│   │   │   ├── [ ] blue.jpg (15096 bytes; blob 93b94edbf8d28be361c4ae6011e88b39fb20bc41)
│   │   │   ├── [ ] config.json (14927 bytes; blob f6a91e88aa6075224adece81ebef40d54f6be01a)
│   │   │   └── [ ] sound.ogg (2063096 bytes; blob 112c361f274b7ee09fdd815473ce4210e899d008)
│   │   ├── cherrymx-blue-pbt/
│   │   │   ├── [ ] blue.jpg (15096 bytes; blob 93b94edbf8d28be361c4ae6011e88b39fb20bc41)
│   │   │   ├── [ ] config.json (14931 bytes; blob e0acb2eaa84f112447920bcd3e08253287f88795)
│   │   │   └── [ ] sound.ogg (2486477 bytes; blob 440f14283131c0bc95a2f2d9de639f61b81e53df)
│   │   ├── cherrymx-brown-abs/
│   │   │   ├── [ ] brown.jpg (12922 bytes; blob ef5b5c360e8d0a8aaff80d16b5c0adb0b122fc3d)
│   │   │   ├── [ ] config.json (14914 bytes; blob 44f69c54be82a2bb1f8a1aab1e2a58f967646d1c)
│   │   │   └── [ ] sound.ogg (1883746 bytes; blob 8caf39c95a7cbebd8b973c4f8ea794f7e8ee1d14)
│   │   ├── cherrymx-brown-pbt/
│   │   │   ├── [ ] brown.jpg (12922 bytes; blob ef5b5c360e8d0a8aaff80d16b5c0adb0b122fc3d)
│   │   │   ├── [ ] config.json (14923 bytes; blob 280f1b3c14c5b1ea3c4c79e1dc7d1e38e3fb140d)
│   │   │   └── [ ] sound.ogg (1941031 bytes; blob bba9c3b04e2c8d3214d52ac088dd3ce4407167ef)
│   │   ├── cherrymx-red-abs/
│   │   │   ├── [ ] config.json (14928 bytes; blob e1e6db45520cb727a8b6ad42ddc716ca1aba4ace)
│   │   │   ├── [ ] red.jpg (14648 bytes; blob 8416725dbad8c8c905f70132c6146ee4fb80d9b4)
│   │   │   └── [ ] sound.ogg (2330601 bytes; blob 23f528e9a4c8e521fd4077f8d84dc9d11b4b4e67)
│   │   ├── eg-crystal-purple/
│   │   │   ├── [ ] config.json (14778 bytes; blob 6a11d294267282cb8d1b1b1c7c713d7d40353d7e)
│   │   │   └── [ ] purple.ogg (331138 bytes; blob c5313579c07be7d3c5d0f3c993a08891cdacb853)
│   │   ├── eg-oreo-classic/
│   │   │   ├── [ ] config.json (17209 bytes; blob 61924ef63f39ca255a523a5ec267a6d1d451d106)
│   │   │   ├── [ ] oreo.jpg (9551 bytes; blob 0824164b400eee1308d92dff683483a3ed712a9f)
│   │   │   └── [ ] oreo.ogg (325094 bytes; blob b9903ddbf821617728ed1213c9947eed2a5ab76f)
│   │   ├── eg-oreo/
│   │   │   ├── [ ] config.json (14760 bytes; blob e03b2a3749e237c2e69852b9d2ea904048269cad)
│   │   │   ├── [ ] oreo.jpg (9551 bytes; blob 0824164b400eee1308d92dff683483a3ed712a9f)
│   │   │   └── [ ] oreo.ogg (325094 bytes; blob b9903ddbf821617728ed1213c9947eed2a5ab76f)
│   │   └── topre-purple-hybrid-pbt/
│   │       ├── [ ] config.json (14987 bytes; blob 7046ebd813d95a95b6c5407d5acff3f21bc1351c)
│   │       ├── [ ] sound.ogg (1600647 bytes; blob 543a292ab85acb3fa27dca5bd11d5f6739299618)
│   │       └── [ ] topre.jpg (14785 bytes; blob 8537b366aa954cc4f8e2af04a492bede2469f821)
│   └── mouse/
│       ├── chat/
│       │   ├── [ ] chat.mp3 (18141 bytes; blob 883b63affdfecb8048fd3f131b8f87e2d8fcb130)
│       │   └── [ ] config.json (624 bytes; blob 47627a895f5d5f41dd2225eca2cc676d63ea3aac)
│       ├── ping/
│       │   ├── [ ] config.json (624 bytes; blob 9d13ff4844368cb66501c536bda1d3e160909791)
│       │   └── [ ] ping.mp3 (35108 bytes; blob 945eac5ec6c1ac3dc42d6518326ee03627305473)
│       ├── vibrate/
│       │   ├── [ ] config.json (633 bytes; blob 103c3756be6d9502bbf315bad28d80b9e7bac446)
│       │   └── [ ] vibrate.mp3 (29584 bytes; blob 4bd2435eae2f265582adf3ba220f96b10ae071c5)
│       └── wooden/
│           ├── [ ] config.json (632 bytes; blob a1f10f3427a66babaaa89b09bae61803cb3812c8)
│           └── [ ] wooden.mp3 (50688 bytes; blob 1c648e98aabee6ab6694850be55d47d2df28eaf9)
├── src/
│   ├── bin/
│   │   └── [ ] pack_convert.rs (23687 bytes; blob d6a443954dc88508dbf5bd1946497657ab243a9a)
│   ├── build_support/
│   │   └── [ ] old_webkit_colors.rs (6635 bytes; blob 91720744e8183a791d73f34eb480be7830fded38)
│   ├── components/
│   │   ├── [ ] app_info.rs (3797 bytes; blob a8ec4e89eb0367ba5e66d01f36033ab47ed98a20)
│   │   ├── customize/
│   │   │   ├── [ ] background_tab.rs (3342 bytes; blob 6e369370a50860c9689a21ce04fda4879d9a4676)
│   │   │   ├── [ ] colors_editor_modal.rs (9013 bytes; blob 46d61425655015b3f61e2100ccc7ee159f1edd18)
│   │   │   ├── [ ] colors_tab.rs (9445 bytes; blob c2b0a0247e46543b2456bcae10e940b8015bffb0)
│   │   │   ├── [ ] current_theme_row.rs (4167 bytes; blob 0a59436a792c7ce570fb3f10636664eb6726098e)
│   │   │   ├── [ ] customize_tabs.rs (1927 bytes; blob b869a7f0261d1cb8d368eb409222653d42003bbf)
│   │   │   ├── [ ] logo_tab.rs (6733 bytes; blob 45fa1267c879b522c4646e95f7cea28d31b48a17)
│   │   │   ├── [ ] look_editor.rs (23989 bytes; blob 133329e9021246a37cf7af19eb52071c9c1f3abd)
│   │   │   ├── [ ] mod.rs (486 bytes; blob 4c0be36939d21277bf401a5b46a4b1e6915491a5)
│   │   │   ├── [ ] part_panel.rs (4713 bytes; blob 7155b1ff10dcda2747818b9ac880d0677fc7d2fd)
│   │   │   ├── [ ] rename_modal.rs (3084 bytes; blob 4236116a2d7424ae561cbe716cb638bf7b47b69a)
│   │   │   ├── [ ] theme_card.rs (12054 bytes; blob b6b0e3f571786c16801e797445d7a5b5bc415b82)
│   │   │   └── [ ] themes_tab.rs (12528 bytes; blob 39d538b0bda20150df82e115bf9b4b39c10695a7)
│   │   ├── [ ] debug_log_viewer.rs (5419 bytes; blob 80f57c04b897d95032c7b7423ef3943cafd8ebf0)
│   │   ├── [ ] device_selector.rs (28854 bytes; blob 4e33d1cb856d3215e4e3deb60c36f0a6ec4da764)
│   │   ├── [ ] dock.rs (2828 bytes; blob 78f9ddc9d1cc3d97439f51ed478591ab6fe1de83)
│   │   ├── [ ] header.rs (9308 bytes; blob fbe76fec7a520a0dd075cadeae248778be103029)
│   │   ├── [ ] logo.rs (9357 bytes; blob 7cc4c82d51c207acc09dd4bf4b23dc2b7f388ac4)
│   │   ├── [ ] mod.rs (276 bytes; blob 2d5670987d1757e3586ef768a299e53550624515)
│   │   ├── pages/
│   │   │   ├── [ ] customize.rs (1131 bytes; blob 83541d50e0150b3376c806aa2c4551b45f158d0d)
│   │   │   ├── [ ] home.rs (8696 bytes; blob 00a216b5c13cba34fd9f3fce94a8bc10d1a8e1d7)
│   │   │   ├── [ ] mod.rs (232 bytes; blob 0a64070293fb0b3309ac55d49e81cbbfba39a8b8)
│   │   │   ├── [ ] mood.rs (16500 bytes; blob 37f2c55aa2850b094d317a036bb9ff0bbb05b089)
│   │   │   ├── [ ] settings.rs (19551 bytes; blob b9d438a0df3a1401b707a84be5fa18c4d342f1f8)
│   │   │   └── [ ] soundpacks.rs (5311 bytes; blob 5b055b53aeeef0c3b92bbf8ebcfda3d606ada29a)
│   │   ├── [ ] soundpack_selector.rs (19364 bytes; blob 99ae1e8b60ebbcda7f5f9997927dd3532448be44)
│   │   ├── [ ] theme_share.rs (9679 bytes; blob 8d74ace640e5053ca4eadf626d264c9e5c49aa2e)
│   │   ├── [ ] titlebar.rs (3039 bytes; blob 1c903eb4162b728ab620c1a3dfd224089ad1bce3)
│   │   ├── ui/
│   │   │   ├── [ ] collapse.rs (5291 bytes; blob ce0f4ddd167463ded6e282a9c92b7cbd79aef17c)
│   │   │   ├── [ ] color_picker.rs (14159 bytes; blob ff3073161445dbf37351ab5d16acf70d6681443c)
│   │   │   ├── [ ] confirm_delete_modal.rs (2015 bytes; blob 670ec2c96e580bd2203f4791d12361e4c0212cdc)
│   │   │   ├── [ ] confirm_modal.rs (987 bytes; blob 54373a9d9c9019340b017640725547ed8731ebfe)
│   │   │   ├── [ ] fill_field.rs (2179 bytes; blob 19c87e11959438467e4f241490bcf3e459e72f7e)
│   │   │   ├── [ ] image_picker.rs (3928 bytes; blob 8febbca93e73b4fd5d01ef9af98b288f7b8372e2)
│   │   │   ├── [ ] library_install_modal.rs (10176 bytes; blob da396499c8b6f0334b6f94311ed6f03b422e7f3b)
│   │   │   ├── [ ] mod.rs (1002 bytes; blob 69767e9c41cddc91cef3da6bdd6aaa87f75878ad)
│   │   │   ├── [ ] pack_cover.rs (3858 bytes; blob 64717b415f8b10178e28ecdb30f6780b58bac5a9)
│   │   │   ├── [ ] page_header.rs (847 bytes; blob f32f4fb97b535ca2e68153e79fb85807231668ac)
│   │   │   ├── [ ] popover_dropdown.rs (0 bytes; blob e69de29bb2d1d6434b8b29ae775ad8c2e48c5391)
│   │   │   ├── [ ] progress_step.rs (3340 bytes; blob 3394f0b9ccc928620235b325e5717ffeafbbb211)
│   │   │   ├── [ ] soundpack_import_modal.rs (19877 bytes; blob 9bd9fb49611fc7839bbec9a4e48fcf5968184ec9)
│   │   │   ├── [ ] soundpack_manager.rs (10622 bytes; blob 0b20bc62136c3e19089628c33309161b1a2f827f)
│   │   │   ├── [ ] soundpack_table.rs (17908 bytes; blob 14ac75d9024d905d7c8cc14df3e9f3db08c4bc62)
│   │   │   ├── [ ] theme_import_modal.rs (26587 bytes; blob 42855c09ce2657ec47da5eee657247853b91bc47)
│   │   │   ├── [ ] toast.rs (3940 bytes; blob dbe89de519f518638c9e89952ef612d24c7d8c8f)
│   │   │   └── [ ] toggler.rs (1741 bytes; blob 91664a386babf4299adfe1eefa71ebba2ef1c5bb)
│   │   ├── [ ] update_button.rs (7401 bytes; blob f2a06a62c0f254b387e3a210a33e51b85aae23be)
│   │   ├── [ ] volume_slider.rs (6233 bytes; blob a3f0279a9bf33bfc190ea1be00a09fdbb462a039)
│   │   └── [ ] window_controller.rs (22561 bytes; blob f93ebd29cbfca5d955069289fbeb59c263005412)
│   ├── libs/
│   │   ├── audio/
│   │   │   ├── [ ] audio_context.rs (4479 bytes; blob 1de177ef539b3e0aafa49b53c2d3c950f1ca81d9)
│   │   │   ├── [ ] engine.rs (45839 bytes; blob c5cb35e7c8375d7394b539743a5a4fc80d32ee46)
│   │   │   ├── [ ] mod.rs (267 bytes; blob 6c69e8145c7746f3bd12685e34877658b726b054)
│   │   │   ├── [ ] resampler.rs (7803 bytes; blob 5b54e8e2a6bf18a0f6f291680162c217300d7393)
│   │   │   └── [ ] soundpack_loader.rs (54373 bytes; blob b9ca00470015ff1373d47a34e641d8a50184df33)
│   │   ├── [ ] bootstrap.rs (14913 bytes; blob 32e2295f3bd0cfbd7950073d8e5c9c76f5708967)
│   │   ├── [ ] cli_args.rs (9533 bytes; blob 90d1856daa832f50fddc7de0ea06d5f97b893d44)
│   │   ├── [ ] console_attach.rs (6760 bytes; blob 3e31d30a24a75e3f3dd700e0057ae45aae79dc98)
│   │   ├── [ ] device_manager.rs (19604 bytes; blob a64f078a42e49db50b60590c774799ef2d5361f5)
│   │   ├── [ ] evdev_input_listener.rs (30223 bytes; blob b95a9e4664ed1b84fb491e9f19406f91e72ae8c5)
│   │   ├── [ ] file_server.rs (0 bytes; blob e69de29bb2d1d6434b8b29ae775ad8c2e48c5391)
│   │   ├── [ ] focused_input_listener.rs (8804 bytes; blob 9ddc86f05b5f82b3934fcc378e31a02ee7761f3c)
│   │   ├── [ ] headless.rs (14824 bytes; blob 69811943d9d54d8364991704db4ef85b160cf477)
│   │   ├── [ ] input_device_manager.rs (19101 bytes; blob 0507fff324e2755072b101655308967dfc8640d3)
│   │   ├── [ ] input_listener.rs (15877 bytes; blob 13cb0f87694a794cdb771159d70eee4de901e7fa)
│   │   ├── [ ] input_manager.rs (1870 bytes; blob d67a2c4fdb5ab346c5a563364b293118e9d286e3)
│   │   ├── [ ] input_worker.rs (4719 bytes; blob 53f1482171bfdddbab96b33a708a2dcf22ab34b5)
│   │   ├── [ ] input_worker_host.rs (28941 bytes; blob c74f014b125174d106d843ac7817befe284af316)
│   │   ├── [ ] mic_activity.rs (3728 bytes; blob 17a29887bcb73a093bcabf6679e5d011ce6299f5)
│   │   ├── mic_activity/
│   │   │   ├── [ ] linux.rs (9567 bytes; blob 68061a925700b66545d84328d5a56d92979a73e2)
│   │   │   ├── [ ] macos.rs (6437 bytes; blob af9465967c6e0866134ae33acca821204ef8d545)
│   │   │   └── [ ] windows.rs (3364 bytes; blob 581cf0f5dea9816cc4043b7b4c4719ba840d1a01)
│   │   ├── [ ] mod.rs (1299 bytes; blob dad59978f31203e833dacb56a11aa7132e7700f2)
│   │   ├── [ ] native_window.rs (7916 bytes; blob bd67c596a3d3cd9206a0c002e17dacd59ccc678b)
│   │   ├── [ ] permissions.rs (39484 bytes; blob f030058958c1e473315948fdf44624f375a4a743)
│   │   ├── [ ] protocol.rs (11209 bytes; blob ddc08a89567de0a12ccad20d4f829dd2d2585014)
│   │   ├── [ ] rawinput_listener.rs (34726 bytes; blob e30e985c15676d3b7934fb19210299c63b1ce206)
│   │   ├── [ ] routes.rs (16022 bytes; blob d892f7de79be583febe34bd884fa517b2175c6fb)
│   │   ├── [ ] single_instance.rs (22810 bytes; blob 9c5e6c2cc91fec4dec01548b3fc097c82f3db47b)
│   │   ├── [ ] single_instance_linux.rs (5676 bytes; blob 6a3eebe02e0cd3c939b723711ab70231bf93e218)
│   │   ├── [ ] theme.rs (2183 bytes; blob a648824b0fc150edaaa84e0489b97ee834b03c26)
│   │   ├── [ ] trace.rs (1365 bytes; blob cb17e364f0049eeba805c4a6b023975ab5e4c568)
│   │   ├── [ ] tray.rs (24206 bytes; blob 4c31b258342aec88245bd3f58ff82d8c253453cc)
│   │   ├── [ ] tray_service.rs (1422 bytes; blob ec6793bfbac01fd5b2d2f4038f025b8a4fcce5db)
│   │   ├── [ ] ui.rs (28484 bytes; blob 11b85b39edf6874b2f28b5d8a10e0b5ff9377a60)
│   │   ├── [ ] window_bounds.rs (17346 bytes; blob be69a73c17d93726cf0d9d6f411f14d77d2579b8)
│   │   └── [ ] window_manager.rs (2567 bytes; blob 53deb1bd0cadaa24859026c802a4bc4765f3516b)
│   ├── [ ] main.rs (17441 bytes; blob 63323961f3a0a005c2187e3fcf82db4f96234015)
│   ├── state/
│   │   ├── [ ] ambiance.rs (39568 bytes; blob ad35ee13ff7e6f861c91b879a31eeb2e49f7b728)
│   │   ├── [ ] app.rs (6612 bytes; blob 27ad7f67a454b0dfa953004ada1abd662d870cbc)
│   │   ├── [ ] config.rs (54233 bytes; blob b3b1238a04d04d73cec4952ad6ee7e0cd86f1d1b)
│   │   ├── [ ] config_writer.rs (23993 bytes; blob 09e77d77c2c7ca1300ee39338a6fa3f8f73c7fc0)
│   │   ├── [ ] keyboard.rs (686 bytes; blob 18774cd3e6460eb45b71e7a80db86cbeea5631a1)
│   │   ├── [ ] manifest.rs (5039 bytes; blob 6d71c06dcc3991f404c5b45590c64ac6b33ae280)
│   │   ├── [ ] mod.rs (205 bytes; blob 7c651a762bf836951739c0fe2eec9ba138281972)
│   │   ├── [ ] paths.rs (66578 bytes; blob 0653ab0b60958e4dee83cde0808341c37e4ccc18)
│   │   ├── [ ] rodio_music.rs (0 bytes; blob e69de29bb2d1d6434b8b29ae775ad8c2e48c5391)
│   │   ├── [ ] saved_themes.rs (42002 bytes; blob e4c4d281e3ee4b6e821cee5a0a05ac94773a5a5d)
│   │   ├── [ ] soundpack.rs (15598 bytes; blob 3dda25c7117336b27a2d92533cecb53409df1585)
│   │   ├── [ ] soundpack_library.rs (9413 bytes; blob 303dd2b7a49353517c794b6ff70fabbb62b7941f)
│   │   └── [ ] themes.rs (16044 bytes; blob 9119cd1491bce47ef40fd6740ab799d31cde93f6)
│   └── utils/
│       ├── [ ] auto_startup.rs (16679 bytes; blob 4664523b91184d64349c71e385ebca28f8dcdec1)
│       ├── [ ] auto_updater.rs (61546 bytes; blob 19b0c6057652978c961ab4cf045c1880df9f8715)
│       ├── [ ] checksum.rs (1109 bytes; blob 16158552a2a2cbec29632b03d3b5e7eaa5ea13ea)
│       ├── [ ] config.rs (12767 bytes; blob 3984e2781016a85db57cf6b77f72672a78972e1f)
│       ├── [ ] config_converter.rs (82644 bytes; blob 43b5e7ea234cc6685fa2e501733ad0f04d644058)
│       ├── [ ] constants.rs (1358 bytes; blob d0eec70f5c98ba70a6808c8768b61f558408dca4)
│       ├── [ ] custom_images.rs (39464 bytes; blob ad8c925fcaf605ead3de063285f618abc400c0ef)
│       ├── [ ] data.rs (3085 bytes; blob e28676d7963a0afaafbdba3eac76c798151b2457)
│       ├── [ ] deep_link.rs (24386 bytes; blob e922747fd9e2101ff91f97715345563aca5b16af)
│       ├── [ ] delay.rs (402 bytes; blob e492bb80f7e7aee493a82a1989fe084a1f2c0390)
│       ├── [ ] legacy_migration.rs (17600 bytes; blob 032d4ebc2e89ad909528a552754c02451c283482)
│       ├── [ ] library_client.rs (15980 bytes; blob 86c62a39d2b61d3474744c2216404a816785ee75)
│       ├── [ ] log_buffer.rs (35909 bytes; blob 1b1cfd51b07e797178b9aba6b374a58121842a1e)
│       ├── [ ] logger.rs (3797 bytes; blob 66ded2e921da1e1cd50c6e43f5ab200bef484b89)
│       ├── [ ] look_undo.rs (7029 bytes; blob f8394e41cbd794bfb8116613c7d4a0d46cde4461)
│       ├── [ ] mod.rs (586 bytes; blob 6db839a2afc400655aa0f3148635dea9a586e7a2)
│       ├── [ ] mood_sounds.rs (11355 bytes; blob fade8c486624c069fd444899b4647b85f935bddf)
│       ├── [ ] notice.rs (3151 bytes; blob 751a0553fdea4ef45462c68397d5540bcd751ffa)
│       ├── [ ] path.rs (3231 bytes; blob 356bc01f3e7e058677c6feb0b80163445a3a2c21)
│       ├── [ ] platform.rs (1057 bytes; blob 83676e90a07acf3e43e49d1b9c869090751b9c5a)
│       ├── [ ] soundpack.rs (11325 bytes; blob 3c84014a159e5d3d413457e5f6d22e7ac9cfef78)
│       ├── [ ] soundpack_installer.rs (40802 bytes; blob 295fa3c6e3edc2ea247f77a3e884b9687ad40325)
│       ├── [ ] soundpack_validator.rs (34810 bytes; blob f927caaada3c24a7ef101ae689d7d7978d83e348)
│       ├── [ ] spacing.rs (566 bytes; blob dcbf90d20c26831e3632a41b520d77784ae908df)
│       ├── [ ] starter_themes.rs (11860 bytes; blob 8c33c4541a8c35c6718bbbeb75fccb54e446750d)
│       ├── [ ] telemetry.rs (15806 bytes; blob 915468d09f1672ccce6155ea1aad57a78f2e7cf5)
│       ├── [ ] theme.rs (4780 bytes; blob 1c1d8a4db1e677cb3874c5ce65b9e332b1f568c2)
│       ├── [ ] theme_library.rs (71485 bytes; blob 79faa809bb30e61933caf66412c6a5da1802372c)
│       ├── [ ] theme_share.rs (118693 bytes; blob 84505c2ecea8b409723894b38aac3ef8b6b0a38a)
│       ├── theme_share/
│       │   ├── fixtures/
│       │   │   ├── [ ] .gitattributes (107 bytes; blob 4f819ba2afeee6f49e40c75a01d6f6a55a4792c6)
│       │   │   └── v1/
│       │   │       ├── [ ] README.md (5143 bytes; blob 50b9e12a1842b10e82633b6d11bce4467b72b335)
│       │   │       ├── [ ] background-color-only.expected.json (2153 bytes; blob 0707f57b06bb585ec331b70e68ce78868c590a1f)
│       │   │       ├── [ ] background-color-only.mvtheme (302 bytes; blob 75c6b8016d2d1383d05d84a2e4e031c36c26c8c2)
│       │   │       ├── [ ] built-in-plain.expected.json (1737 bytes; blob abd42ec0d85db7ee5555a01582ed5b401a000f64)
│       │   │       ├── [ ] built-in-plain.mvtheme (200 bytes; blob c35c36a6789c75c033725390d9484fd8ab34e3e7)
│       │   │       ├── [ ] custom-full.expected.json (5020 bytes; blob 1498fcd959b8e8a44bf34d1b8cce77fc6ca8993e)
│       │   │       ├── [ ] custom-full.mvtheme (2359 bytes; blob 0038f4d7a4a60d33e4c2e23dd09a13598b9881a2)
│       │   │       ├── [ ] library-rewritten.expected.json (3100 bytes; blob 0304dfc352cd1fcd0d36ed19cff0bfc9ce9b60f8)
│       │   │       ├── [ ] library-rewritten.mvtheme (661 bytes; blob 344a3c2bb0a3d40698aa4d4ef92db78beac5c4fc)
│       │   │       ├── [ ] logo-colors-only.expected.json (2556 bytes; blob a6b4d51dedc9661706fbb640bef3fd05b10ea31a)
│       │   │       ├── [ ] logo-colors-only.mvtheme (347 bytes; blob 75a2fe55df74bed365538e3029bd59a49ff5feeb)
│       │   │       ├── [ ] older-empty-colors.expected.json (2929 bytes; blob d8f0274d718a80099c69dffaef9dbe4a48abe4f3)
│       │   │       ├── [ ] older-empty-colors.mvtheme (305 bytes; blob 6e203c345eb5ac9bacecff5d588461776b875c11)
│       │   │       ├── [ ] unknown-fields.expected.json (2936 bytes; blob 3bdb74aa4a3977af61d05b1e1aa263b32a6bf505)
│       │   │       └── [ ] unknown-fields.mvtheme (608 bytes; blob a88b2a917f6da11e7e48d08283dc8610f9cb386f)
│       │   ├── [ ] preview.rs (13521 bytes; blob c42c763b272d410e253259c4e5f190f5efe1fa8a)
│       │   └── [ ] wire_v1.rs (8025 bytes; blob 91c9aa590f52ddc4e42a1d4aa5ef8e1229347f75)
│       ├── [ ] time.rs (1679 bytes; blob 8a4e7aa5c7188c6bd4bce19516705c680b83ec71)
│       └── [ ] update_installer.rs (24358 bytes; blob 32b5dca7c99ac9ebebf96656c7cfb51677848765)
├── [ ] style.css (251 bytes; blob 0cd4d329ec0297c969dd9bca8c12ef3a1552ae16)
└── [ ] tailwind.config.js (436 bytes; blob 50affb0e1588433e900be7c85014d6ab95330e13)
```
