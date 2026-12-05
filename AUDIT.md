# Audit keamanan Mechvibes

- Branch: `security/privacy-soundpack-hardening`
- Snapshot commit: `270b667d96c1c369a54722e0a99857c0f58751c4`
- Snapshot tree: `4a2ee672d283950b2e45cc0b0cba33101b16a451`
- Dibuat dari Git tree recursive yang tidak terpotong; 376 entri (316 file, 60 direktori).
- Cakupan: hanya branch di atas. Branch `main` tidak diperiksa.
- Checklist `[x]` hanya diberikan setelah satu file berhasil diambil utuh dan blob SHA hasil fetch sama dengan SHA pada tree snapshot. File yang terpotong, gagal diambil, atau SHA-nya tidak cocok tetap `[ ]`.
- File biner dicatat dalam tree; tidak dianggap telah dibaca sebagai kode sumber hanya karena metadata/hash tersedia.
- `AUDIT.md` dibuat setelah snapshot tree awal, sehingga belum termasuk dalam inventaris snapshot yang diaudit.

## Hasil audit

Belum selesai.


## Catatan pembacaan file

| Path | Blob SHA cocok | Baris | Karakter | Kutipan baris terakhir | Status |
|---|---:|---:|---:|---|---|
| `src/libs/permissions.rs` | cocok | 1060 | 39460 | `}` | lengkap |
| `src/utils/telemetry.rs` | cocok | 445 | 15802 | `}` | lengkap |
| `src/utils/logger.rs` | cocok | 111 | 3795 | `}` | lengkap |
| `src/libs/input_listener.rs` | cocok | 380 | 15847 | `}` | lengkap |
| `src/libs/mic_activity.rs` | cocok | 107 | 3724 | `}` | lengkap |
| `src/main.rs` | cocok | 413 | 17395 | `}` | lengkap |
| `src/state/config_writer.rs` | cocok | 613 | 23989 | `}` | lengkap |
| `src/state/config.rs` | cocok | 1262 | 54211 | `}` | lengkap |
| `src/libs/evdev_input_listener.rs` | cocok | 802 | 30189 | `}` | lengkap |
| `src/libs/rawinput_listener.rs` | cocok | 980 | 34726 | `}` | lengkap |
| `src/libs/input_worker_host.rs` | cocok | 801 | 28933 | `}` | lengkap |
| `src/libs/input_worker.rs` | cocok | 114 | 4719 | `}` | lengkap |
| `src/libs/focused_input_listener.rs` | cocok | 267 | 8796 | `}` | lengkap |
| `src/libs/mic_activity/linux.rs` | cocok | 275 | 9559 | `}` | lengkap |
| `src/libs/mic_activity/macos.rs` | cocok | 189 | 6437 | `}` | lengkap |
| `src/libs/mic_activity/windows.rs` | cocok | 87 | 3362 | `}` | lengkap |
| `src/libs/bootstrap.rs` | cocok | 350 | 14891 | `}` | lengkap |

## Temuan yang benar-benar merugikan pengguna sehari-hari

Belum selesai.

## Tree lengkap pada snapshot branch

```text
mechvibes/
├── .githooks/
│   ├── [ ] pre-commit — 425 bytes; blob c6c98ce2570279db249a07ce694be3e2f9e4e316; path: .githooks/pre-commit
│   └── [ ] pre-push — 415 bytes; blob f26cb42d2cc64e4765b50003b4f0719999c3e9b8; path: .githooks/pre-push
├── .github/
│   ├── actions/
│   │   └── linux-system-deps/
│   │       └── [ ] action.yml — 1206 bytes; blob f5883575d1cf8f0e5bcce1b16808a834c097aab2; path: .github/actions/linux-system-deps/action.yml
│   └── workflows/
│       ├── [ ] announce-release.yml — 7953 bytes; blob 069966ed17bbe6a7073ef67adabea60661ce7e3d; path: .github/workflows/announce-release.yml
│       ├── [ ] ci.yml — 18460 bytes; blob 2bfa022929e077ec78f164849305950c7361d169; path: .github/workflows/ci.yml
│       └── [ ] winget.yml — 1666 bytes; blob 4d86f78f9c6b768dfc14a1e375e75dd580eea4f2; path: .github/workflows/winget.yml
├── [ ] .gitignore — 1120 bytes; blob 764458393bd137000a351db17d7d9f86919bee02; path: .gitignore
├── [ ] .mise.toml — 258 bytes; blob 02dd2f5258c431f769e2dd6f5ea49a871d25df48; path: .mise.toml
├── [ ] .prettierrc.json — 200 bytes; blob 4535de704799b4815ecc08d9286d2ab314195667; path: .prettierrc.json
├── [ ] .repomixignore — 209 bytes; blob 9056cff8ca06a7d9acb47cc8bbd01753a99b61bd; path: .repomixignore
├── [ ] AppImageBuilder.yml — 1206 bytes; blob 43c2510707f81a7c60676fb3e2617295e7bf40f9; path: AppImageBuilder.yml
├── [ ] CHANGELOG.md — 60922 bytes; blob 6f57227b8239f4912f5a4661a193a2e6bf6f4cfa; path: CHANGELOG.md
├── [ ] CLAUDE.md — 2217 bytes; blob e215bc5a8afe983f082732347c453383df43cd7c; path: CLAUDE.md
├── [ ] Cargo.lock — 198397 bytes; blob 9d28de8971c25248275c0751500540544f950ba9; path: Cargo.lock
├── [ ] Cargo.lock.backup — 198617 bytes; blob 80e1780b3146e2a69a2eaed8232cbd64dd8f4eef; path: Cargo.lock.backup
├── [ ] Cargo.toml — 7321 bytes; blob f3f58d959a3a30bd7a7ce5cb731f65c1b10d1dad; path: Cargo.toml
├── [ ] Dioxus.toml — 1264 bytes; blob 8d167a59706eff1172e203bd660517273f7fe443; path: Dioxus.toml
├── [ ] LICENSE — 1071 bytes; blob 6a58ce5e60514f44e4767b86f30492a38d851fc0; path: LICENSE
├── [ ] README-macos.txt — 3886 bytes; blob 1cee6736fd1ee7b16484908c85caa1e795e7e22e; path: README-macos.txt
├── [ ] README.md — 17337 bytes; blob 449f94c72d0106ce4ce500c2bb1758c8d786d0f9; path: README.md
├── assets/
│   ├── [ ] app.manifest — 1433 bytes; blob f4ae792894eede9df54ebcc06b71dd06ceb635e4; path: assets/app.manifest
│   ├── [ ] favicon.ico — 154096 bytes; blob 47cd640a7529f8e89c3dc5861469cdb080623615; path: assets/favicon.ico
│   ├── fonts/
│   │   ├── [ ] Lato-Black.ttf — 69500 bytes; blob 4340502d93c09da91560c862cabf3f6055704149; path: assets/fonts/Lato-Black.ttf
│   │   ├── [ ] Lato-BlackItalic.ttf — 72000 bytes; blob 4df1555e6f982bdefe51bb08f91494d7801cf0f0; path: assets/fonts/Lato-BlackItalic.ttf
│   │   ├── [ ] Lato-Bold.ttf — 73332 bytes; blob 016068b486e1bd1d73743185c2752b7b1b843701; path: assets/fonts/Lato-Bold.ttf
│   │   ├── [ ] Lato-BoldItalic.ttf — 77732 bytes; blob a05d50320511f7ecb6076343707068c68d189981; path: assets/fonts/Lato-BoldItalic.ttf
│   │   ├── [ ] Lato-Italic.ttf — 75792 bytes; blob 0d0f69ea0399fa45ad6e5791dc402fedf3a1a151; path: assets/fonts/Lato-Italic.ttf
│   │   ├── [ ] Lato-Light.ttf — 77208 bytes; blob dfa72ce808fbb783042da88ce1bae5d9adb54fb6; path: assets/fonts/Lato-Light.ttf
│   │   ├── [ ] Lato-LightItalic.ttf — 49080 bytes; blob 12f2b6c7d1475fe5a3506b8517f0cba76814f82c; path: assets/fonts/Lato-LightItalic.ttf
│   │   ├── [ ] Lato-Regular.ttf — 75152 bytes; blob bb2e8875a993f9c7d9e45d0eeffa839550cc6287; path: assets/fonts/Lato-Regular.ttf
│   │   ├── [ ] Lato-Thin.ttf — 69976 bytes; blob ba58da1a13d2259ee2d585d4d3cbd7657c03dabd; path: assets/fonts/Lato-Thin.ttf
│   │   └── [ ] Lato-ThinItalic.ttf — 48864 bytes; blob 4d82766d190747a5d5438d288f936f5114764759; path: assets/fonts/Lato-ThinItalic.ttf
│   ├── [ ] icon.ico — 154096 bytes; blob 47cd640a7529f8e89c3dc5861469cdb080623615; path: assets/icon.ico
│   ├── [ ] icon.png — 278201 bytes; blob 57f187669023bd48dc86bb467e1c6356be54307b; path: assets/icon.png
│   ├── sounds/
│   │   ├── [ ] chatter.mp3 — 1132800 bytes; blob 70a8c76626f3eb5dc2629a112cf3fb9372962fd9; path: assets/sounds/chatter.mp3
│   │   ├── [ ] cricket.mp3 — 444395 bytes; blob 7c73bc0842161aa28a0f72052415be7b3e527abc; path: assets/sounds/cricket.mp3
│   │   ├── [ ] fire.mp3 — 1791599 bytes; blob 155df3eb7a14d7db56b8cbebd03d788ffcb56bf7; path: assets/sounds/fire.mp3
│   │   ├── [ ] forest.mp3 — 5111726 bytes; blob 15483d045752260cd3807dc80f1f32f73b5524fb; path: assets/sounds/forest.mp3
│   │   ├── [ ] ocean.mp3 — 436841 bytes; blob 8f7b453074058206b35b73bfdbb6c5eb101d27c7; path: assets/sounds/ocean.mp3
│   │   ├── [ ] rain.mp3 — 1375588 bytes; blob 253f5f199b6d6276b3ec068c8b8b661765b305c4; path: assets/sounds/rain.mp3
│   │   ├── [ ] river.mp3 — 1609487 bytes; blob f51940b0a454aa746bad172f2d0de68e2aa8d189; path: assets/sounds/river.mp3
│   │   ├── [ ] stream.mp3 — 2245487 bytes; blob 3823ecc41b35056acbcd9eec57e8cca3c89e205d; path: assets/sounds/stream.mp3
│   │   ├── [ ] thunderstorm.mp3 — 2024749 bytes; blob bf1bd9fe8143e5f64d17c8a498ca37689611fead; path: assets/sounds/thunderstorm.mp3
│   │   └── [ ] wind.mp3 — 10560992 bytes; blob 4393ca8244b95e0f9277897b4c7abb0f7615afd5; path: assets/sounds/wind.mp3
│   ├── starter-themes/
│   │   ├── [ ] .gitattributes — 79 bytes; blob d3622ccc0ec74e9302eb363c2367ee6f57b7e074; path: assets/starter-themes/.gitattributes
│   │   ├── [ ] CREDITS.md — 1324 bytes; blob a9632accbc1acbd3a5c1378c99ce94b9c7d79421; path: assets/starter-themes/CREDITS.md
│   │   ├── [ ] midnight-blue.mvtheme — 607 bytes; blob f13e76d172f44f4103b81da33ab0f1daf3dea961; path: assets/starter-themes/midnight-blue.mvtheme
│   │   ├── [ ] rainy-cafe.mvtheme — 591 bytes; blob 01db6111b176c28eae4ea351b7fab439b3b3eeaa; path: assets/starter-themes/rainy-cafe.mvtheme
│   │   ├── [ ] retro-beige.mvtheme — 596 bytes; blob af6f229e2733c7c98a3dce3c59089414bbdd095d; path: assets/starter-themes/retro-beige.mvtheme
│   │   └── [ ] rgb-night.mvtheme — 599 bytes; blob 37520d36587020cc41285166f88ba6a331c62512; path: assets/starter-themes/rgb-night.mvtheme
│   ├── [ ] style.css — 192589 bytes; blob 3a8f65dde592d113350a508c638912f88f593b26; path: assets/style.css
│   └── [ ] theme-file.ico — 42615 bytes; blob 6698e182e73a88591f0c9c7f772c84f5861900d0; path: assets/theme-file.ico
├── [ ] build.rs — 5993 bytes; blob 855584f70f1c71de46149263dee6c36012e45a55; path: build.rs
├── docs/
│   ├── [ ] 260731-input-audio-refactor-plan.md — 11706 bytes; blob 0828667bbe883c6014865167836309f185560fcd; path: docs/260731-input-audio-refactor-plan.md
│   ├── [ ] codebase-summary.md — 30129 bytes; blob 8a42b26783c7aa49c1d7be7c9addb73211acabd9; path: docs/codebase-summary.md
│   ├── [ ] deployment-guide.md — 32060 bytes; blob da902b0f9114c9140b9243ac6d02b9022775c87f; path: docs/deployment-guide.md
│   ├── images/
│   │   └── [ ] cover.webp — 346448 bytes; blob e303b830d82517467b27d9b2f667a5e1edf5fcd6; path: docs/images/cover.webp
│   ├── [ ] soundpack-config-v2.md — 24993 bytes; blob bf5c51ee025fab870b5adc5df13578092616e178; path: docs/soundpack-config-v2.md
│   ├── [ ] soundpack-config-v2.schema.json — 3563 bytes; blob 23beb2547d1be8d43a7673ee8ea2e47bbca60952; path: docs/soundpack-config-v2.schema.json
│   ├── [ ] system-architecture.md — 34375 bytes; blob 20bf9bb1344d2d73722da8c31550aac7b46c0e5c; path: docs/system-architecture.md
│   └── [ ] theme-file-format.md — 15816 bytes; blob 10fd7091a2fd6f7e9f9512c54305c64f06f62b9b; path: docs/theme-file-format.md
├── [ ] favicon.ico — 154096 bytes; blob 47cd640a7529f8e89c3dc5861469cdb080623615; path: favicon.ico
├── installer/
│   └── windows/
│       └── [ ] mechvibes-setup.iss — 14860 bytes; blob 01688c277de9cd3111696c0e76e049cd81f4d782; path: installer/windows/mechvibes-setup.iss
├── [ ] mechvibes.desktop — 344 bytes; blob 2b284c54d29856337ddca3d7e78b93a1ca86b3f9; path: mechvibes.desktop
├── [ ] package.json — 342 bytes; blob 8f458c4461f863172ecf2d82ef53782424d7deee; path: package.json
├── packaging/
│   └── linux/
│       ├── [ ] application-x-mechvibes-theme.png — 24326 bytes; blob dbb1638f163881da808777579d15e236a52e4c51; path: packaging/linux/application-x-mechvibes-theme.png
│       └── [ ] mechvibes.xml — 858 bytes; blob d23d3b73eadbbb15188cae2042e713842d6aafd5; path: packaging/linux/mechvibes.xml
├── patches/
│   └── rdev/
│       ├── [ ] .cargo-ok — 7 bytes; blob 5f8b795830acbab5961c1a28c76a7916c9631493; path: patches/rdev/.cargo-ok
│       ├── [ ] .cargo_vcs_info.json — 94 bytes; blob 8ce445076b096b7076c93d82defce62f22a6d37c; path: patches/rdev/.cargo_vcs_info.json
│       ├── .github/
│       │   └── workflows/
│       │       └── [ ] rust.yml — 1467 bytes; blob ec1b99476f7f574aea906513c9f130bf633191ac; path: patches/rdev/.github/workflows/rust.yml
│       ├── [ ] .gitignore — 19 bytes; blob 96ef6c0b944e24fc22f51f18136cd62ffd5b0b8f; path: patches/rdev/.gitignore
│       ├── [ ] Cargo.toml — 2830 bytes; blob ad334d1b8bc8af02bdf620b2baa1737e2d518069; path: patches/rdev/Cargo.toml
│       ├── [ ] Cargo.toml.orig — 1951 bytes; blob 6f37864028907da1db6aa743ce225f4289653b90; path: patches/rdev/Cargo.toml.orig
│       ├── [ ] LICENSE — 1070 bytes; blob 5be113824f99a51876c9415352e7f7bb4c8d319b; path: patches/rdev/LICENSE
│       ├── [ ] README.md — 7834 bytes; blob e24723625256660ed4d64cde65b113a2e80813b8; path: patches/rdev/README.md
│       ├── [ ] README.tpl — 235 bytes; blob 9f9061ed04618b1921f92d031dcbd7f6e21f55b7; path: patches/rdev/README.tpl
│       ├── examples/
│       │   ├── [ ] channel.rs — 560 bytes; blob 5f7158acd52f90d1d8988601012ebbb0449f184e; path: patches/rdev/examples/channel.rs
│       │   ├── [ ] display.rs — 129 bytes; blob b51848a41ffd8a11e3fec827b8898db00f2f72bb; path: patches/rdev/examples/display.rs
│       │   ├── [ ] grab.rs — 428 bytes; blob 6f7f04ad361a6840ef46e99f1f1da6189e5286ad; path: patches/rdev/examples/grab.rs
│       │   ├── [ ] keyboard_state.rs — 734 bytes; blob 833eee9636d75fb64b06250b6fe36ecb8c4105bc; path: patches/rdev/examples/keyboard_state.rs
│       │   ├── [ ] listen.rs — 226 bytes; blob 378529475251a10126b682af0a71821e5d99d452; path: patches/rdev/examples/listen.rs
│       │   ├── [ ] serialize.rs — 513 bytes; blob 800fcebf2f381345035c0d1a4d6ac6cebf405498; path: patches/rdev/examples/serialize.rs
│       │   ├── [ ] simulate.rs — 794 bytes; blob 1f50f042de940b4beb0532deb188b746ac7e1a2c; path: patches/rdev/examples/simulate.rs
│       │   └── [ ] tokio_channel.rs — 552 bytes; blob 57b29cf8e8bd45752ed8e73d49eb4140799150fe; path: patches/rdev/examples/tokio_channel.rs
│       ├── [ ] rustfmt.toml — 16 bytes; blob c51666e8f4d24175dd874d832718c5e56be8e193; path: patches/rdev/rustfmt.toml
│       ├── src/
│       │   ├── [ ] lib.rs — 14527 bytes; blob 4aee56d08888fb0c5a746dbc122df17dff888292; path: patches/rdev/src/lib.rs
│       │   ├── linux/
│       │   │   ├── [ ] common.rs — 4013 bytes; blob 94ecbb998aa39e44de334a67ab742c4e34563cd3; path: patches/rdev/src/linux/common.rs
│       │   │   ├── [ ] display.rs — 249 bytes; blob d50e91f70772b5877625c6ba7abc5ebfe8f8cf03; path: patches/rdev/src/linux/display.rs
│       │   │   ├── [ ] grab.rs — 17030 bytes; blob 7ced7d2aa4b240a6237fabe7cce95f625c374c18; path: patches/rdev/src/linux/grab.rs
│       │   │   ├── [ ] keyboard.rs — 8001 bytes; blob 0ac7181e97dad592eaf1a7461f81da41917a2009; path: patches/rdev/src/linux/keyboard.rs
│       │   │   ├── [ ] keycodes.rs — 2749 bytes; blob 85adecf3fd4eb8725df07ca76f23bccf2256cd78; path: patches/rdev/src/linux/keycodes.rs
│       │   │   ├── [ ] listen.rs — 3567 bytes; blob dac0cd82a9df69cbf618ed0644c95f5b7cb618d6; path: patches/rdev/src/linux/listen.rs
│       │   │   ├── [ ] mod.rs — 397 bytes; blob bf073fa894962c73ef2bda88728d4b0f4b52501c; path: patches/rdev/src/linux/mod.rs
│       │   │   └── [ ] simulate.rs — 3653 bytes; blob 8fa3b539c07fcb7f36ea7c00a0d991400eea18c5; path: patches/rdev/src/linux/simulate.rs
│       │   ├── macos/
│       │   │   ├── [ ] common.rs — 5519 bytes; blob 16c0371042d88480bd8663dd1ea3cf85936eea91; path: patches/rdev/src/macos/common.rs
│       │   │   ├── [ ] display.rs — 216 bytes; blob 00dc66c4e158535882364437b2277ae05fec26da; path: patches/rdev/src/macos/display.rs
│       │   │   ├── [ ] grab.rs — 2012 bytes; blob dd8de0fd13a92c511571f4c375b5461fd4b999ab; path: patches/rdev/src/macos/grab.rs
│       │   │   ├── [ ] keyboard.rs — 7862 bytes; blob 2a92f18ff1f6ce8185e9109ed424a3faf2edf10d; path: patches/rdev/src/macos/keyboard.rs
│       │   │   ├── [ ] keycodes.rs — 8140 bytes; blob eeb6f98ed9ca7ac25ef1093fc3c41f258e5a6db4; path: patches/rdev/src/macos/keycodes.rs
│       │   │   ├── [ ] listen.rs — 1974 bytes; blob 611ea8cccef4e3c1121c13d472e422bcbdaff6cb; path: patches/rdev/src/macos/listen.rs
│       │   │   ├── [ ] mod.rs — 359 bytes; blob 43ce23fb7e57900f2036f7007dc6d516e4fa9726; path: patches/rdev/src/macos/mod.rs
│       │   │   └── [ ] simulate.rs — 3262 bytes; blob 6242e19564d1d79efe04614c1bc9ef920d787a19; path: patches/rdev/src/macos/simulate.rs
│       │   ├── [ ] rdev.rs — 7224 bytes; blob 277be3b052b54bac41b32224a6d6d09f446fe219; path: patches/rdev/src/rdev.rs
│       │   └── windows/
│       │       ├── [ ] common.rs — 4867 bytes; blob 1e94d7e12f22526f7d26bedc727586f64f779627; path: patches/rdev/src/windows/common.rs
│       │       ├── [ ] display.rs — 501 bytes; blob c7db82f675cf648b78f575eebee9c8f6bdebac1a; path: patches/rdev/src/windows/display.rs
│       │       ├── [ ] grab.rs — 2912 bytes; blob 7a53abf2fde771ced907bcf9244e771ed83bbb76; path: patches/rdev/src/windows/grab.rs
│       │       ├── [ ] keyboard.rs — 5999 bytes; blob 7eeb2753980ea66f6662e96ee8dd4dd9573fd8e2; path: patches/rdev/src/windows/keyboard.rs
│       │       ├── [ ] keycodes.rs — 3044 bytes; blob c3707f768b9aa795217d0fb4d60cf0a6fc3798cb; path: patches/rdev/src/windows/keycodes.rs
│       │       ├── [ ] listen.rs — 2451 bytes; blob b8bbe9af8a3c50d4312803fb534bcb6f17bdd11a; path: patches/rdev/src/windows/listen.rs
│       │       ├── [ ] mod.rs — 391 bytes; blob 8ef404f393e2267a5d9c01437f6eb44d8865e666; path: patches/rdev/src/windows/mod.rs
│       │       └── [ ] simulate.rs — 4661 bytes; blob cd62e2204c02cb49a0f3c95de6a17bdc59376133; path: patches/rdev/src/windows/simulate.rs
│       └── tests/
│           ├── [ ] grab.rs — 2236 bytes; blob a3fad1e8f681e79009a6edff1cf12de330487baa; path: patches/rdev/tests/grab.rs
│           └── [ ] listen_and_simulate.rs — 2197 bytes; blob 03b9809d05d2e330aa0f2490e34dce48dde1df76; path: patches/rdev/tests/listen_and_simulate.rs
├── [ ] pnpm-lock.yaml — 36721 bytes; blob c6a6bc4d991502284eb7076ce414710c46a51c49; path: pnpm-lock.yaml
├── [ ] pnpm-workspace.yaml — 51 bytes; blob da497ac91e253d556209cc45e1ea779e7f804ad9; path: pnpm-workspace.yaml
├── [ ] postcss.config.js — 70 bytes; blob 9efd25b0b43ba9452392e5ea87041bfcb62ca51b; path: postcss.config.js
├── scripts/
│   ├── [ ] build-linux-appimage.sh — 16629 bytes; blob 82b3ea0c0ace7b83a2299d41503a37d6a0269d1d; path: scripts/build-linux-appimage.sh
│   ├── [ ] build-macos-app.sh — 11222 bytes; blob ad0816ac572790f75e1c13042b633057b6806292; path: scripts/build-macos-app.sh
│   ├── [ ] build-windows-installer.ps1 — 9588 bytes; blob 8333e721ce8c9af05132e579ece9955d24f32a5d; path: scripts/build-windows-installer.ps1
│   ├── [ ] bump-version.ps1 — 5674 bytes; blob a8c94f10487401b8df44821465ea1882d309b86e; path: scripts/bump-version.ps1
│   ├── [ ] ci-check.sh — 1420 bytes; blob e58296bc587c65263c18e5fa5b0c443109186c6d; path: scripts/ci-check.sh
│   ├── [ ] extract-changelog.ps1 — 2129 bytes; blob b8b13f621cc0dd059cc8d13d47070deea6fc3867; path: scripts/extract-changelog.ps1
│   └── lib/
│       └── [ ] common.sh — 5137 bytes; blob 4c71855c82f0d7a93dfabf6eca540df02cbb578f; path: scripts/lib/common.sh
├── soundpacks/
│   ├── keyboard/
│   │   ├── cherrymx-black-abs/
│   │   │   ├── [ ] black.jpg — 194259 bytes; blob 1e2fbfd60f63143c53b5dd512644e7756c773b4a; path: soundpacks/keyboard/cherrymx-black-abs/black.jpg
│   │   │   ├── [ ] config.json — 14942 bytes; blob 240c46b782a8cccbf457245c8c0486a5f7897e3a; path: soundpacks/keyboard/cherrymx-black-abs/config.json
│   │   │   └── [ ] sound.ogg — 2661746 bytes; blob 2318e11de85a263be0b2db82382937e4effbe0ba; path: soundpacks/keyboard/cherrymx-black-abs/sound.ogg
│   │   ├── cherrymx-black-pbt/
│   │   │   ├── [ ] black.jpg — 194259 bytes; blob 1e2fbfd60f63143c53b5dd512644e7756c773b4a; path: soundpacks/keyboard/cherrymx-black-pbt/black.jpg
│   │   │   ├── [ ] config.json — 14922 bytes; blob 156b9dd159d6cb3c4bb638ca7f891d06b476a8fc; path: soundpacks/keyboard/cherrymx-black-pbt/config.json
│   │   │   └── [ ] sound.ogg — 1978897 bytes; blob d1ca80144a0613d89ab3a68290aed514d1509aca; path: soundpacks/keyboard/cherrymx-black-pbt/sound.ogg
│   │   ├── cherrymx-blue-abs/
│   │   │   ├── [ ] blue.jpg — 15096 bytes; blob 93b94edbf8d28be361c4ae6011e88b39fb20bc41; path: soundpacks/keyboard/cherrymx-blue-abs/blue.jpg
│   │   │   ├── [ ] config.json — 14927 bytes; blob f6a91e88aa6075224adece81ebef40d54f6be01a; path: soundpacks/keyboard/cherrymx-blue-abs/config.json
│   │   │   └── [ ] sound.ogg — 2063096 bytes; blob 112c361f274b7ee09fdd815473ce4210e899d008; path: soundpacks/keyboard/cherrymx-blue-abs/sound.ogg
│   │   ├── cherrymx-blue-pbt/
│   │   │   ├── [ ] blue.jpg — 15096 bytes; blob 93b94edbf8d28be361c4ae6011e88b39fb20bc41; path: soundpacks/keyboard/cherrymx-blue-pbt/blue.jpg
│   │   │   ├── [ ] config.json — 14931 bytes; blob e0acb2eaa84f112447920bcd3e08253287f88795; path: soundpacks/keyboard/cherrymx-blue-pbt/config.json
│   │   │   └── [ ] sound.ogg — 2486477 bytes; blob 440f14283131c0bc95a2f2d9de639f61b81e53df; path: soundpacks/keyboard/cherrymx-blue-pbt/sound.ogg
│   │   ├── cherrymx-brown-abs/
│   │   │   ├── [ ] brown.jpg — 12922 bytes; blob ef5b5c360e8d0a8aaff80d16b5c0adb0b122fc3d; path: soundpacks/keyboard/cherrymx-brown-abs/brown.jpg
│   │   │   ├── [ ] config.json — 14914 bytes; blob 44f69c54be82a2bb1f8a1aab1e2a58f967646d1c; path: soundpacks/keyboard/cherrymx-brown-abs/config.json
│   │   │   └── [ ] sound.ogg — 1883746 bytes; blob 8caf39c95a7cbebd8b973c4f8ea794f7e8ee1d14; path: soundpacks/keyboard/cherrymx-brown-abs/sound.ogg
│   │   ├── cherrymx-brown-pbt/
│   │   │   ├── [ ] brown.jpg — 12922 bytes; blob ef5b5c360e8d0a8aaff80d16b5c0adb0b122fc3d; path: soundpacks/keyboard/cherrymx-brown-pbt/brown.jpg
│   │   │   ├── [ ] config.json — 14923 bytes; blob 280f1b3c14c5b1ea3c4c79e1dc7d1e38e3fb140d; path: soundpacks/keyboard/cherrymx-brown-pbt/config.json
│   │   │   └── [ ] sound.ogg — 1941031 bytes; blob bba9c3b04e2c8d3214d52ac088dd3ce4407167ef; path: soundpacks/keyboard/cherrymx-brown-pbt/sound.ogg
│   │   ├── cherrymx-red-abs/
│   │   │   ├── [ ] config.json — 14928 bytes; blob e1e6db45520cb727a8b6ad42ddc716ca1aba4ace; path: soundpacks/keyboard/cherrymx-red-abs/config.json
│   │   │   ├── [ ] red.jpg — 14648 bytes; blob 8416725dbad8c8c905f70132c6146ee4fb80d9b4; path: soundpacks/keyboard/cherrymx-red-abs/red.jpg
│   │   │   └── [ ] sound.ogg — 2330601 bytes; blob 23f528e9a4c8e521fd4077f8d84dc9d11b4b4e67; path: soundpacks/keyboard/cherrymx-red-abs/sound.ogg
│   │   ├── eg-crystal-purple/
│   │   │   ├── [ ] config.json — 14778 bytes; blob 6a11d294267282cb8d1b1b1c7c713d7d40353d7e; path: soundpacks/keyboard/eg-crystal-purple/config.json
│   │   │   └── [ ] purple.ogg — 331138 bytes; blob c5313579c07be7d3c5d0f3c993a08891cdacb853; path: soundpacks/keyboard/eg-crystal-purple/purple.ogg
│   │   ├── eg-oreo-classic/
│   │   │   ├── [ ] config.json — 17209 bytes; blob 61924ef63f39ca255a523a5ec267a6d1d451d106; path: soundpacks/keyboard/eg-oreo-classic/config.json
│   │   │   ├── [ ] oreo.jpg — 9551 bytes; blob 0824164b400eee1308d92dff683483a3ed712a9f; path: soundpacks/keyboard/eg-oreo-classic/oreo.jpg
│   │   │   └── [ ] oreo.ogg — 325094 bytes; blob b9903ddbf821617728ed1213c9947eed2a5ab76f; path: soundpacks/keyboard/eg-oreo-classic/oreo.ogg
│   │   ├── eg-oreo/
│   │   │   ├── [ ] config.json — 14760 bytes; blob e03b2a3749e237c2e69852b9d2ea904048269cad; path: soundpacks/keyboard/eg-oreo/config.json
│   │   │   ├── [ ] oreo.jpg — 9551 bytes; blob 0824164b400eee1308d92dff683483a3ed712a9f; path: soundpacks/keyboard/eg-oreo/oreo.jpg
│   │   │   └── [ ] oreo.ogg — 325094 bytes; blob b9903ddbf821617728ed1213c9947eed2a5ab76f; path: soundpacks/keyboard/eg-oreo/oreo.ogg
│   │   └── topre-purple-hybrid-pbt/
│   │       ├── [ ] config.json — 14987 bytes; blob 7046ebd813d95a95b6c5407d5acff3f21bc1351c; path: soundpacks/keyboard/topre-purple-hybrid-pbt/config.json
│   │       ├── [ ] sound.ogg — 1600647 bytes; blob 543a292ab85acb3fa27dca5bd11d5f6739299618; path: soundpacks/keyboard/topre-purple-hybrid-pbt/sound.ogg
│   │       └── [ ] topre.jpg — 14785 bytes; blob 8537b366aa954cc4f8e2af04a492bede2469f821; path: soundpacks/keyboard/topre-purple-hybrid-pbt/topre.jpg
│   └── mouse/
│       ├── chat/
│       │   ├── [ ] chat.mp3 — 18141 bytes; blob 883b63affdfecb8048fd3f131b8f87e2d8fcb130; path: soundpacks/mouse/chat/chat.mp3
│       │   └── [ ] config.json — 624 bytes; blob 47627a895f5d5f41dd2225eca2cc676d63ea3aac; path: soundpacks/mouse/chat/config.json
│       ├── ping/
│       │   ├── [ ] config.json — 624 bytes; blob 9d13ff4844368cb66501c536bda1d3e160909791; path: soundpacks/mouse/ping/config.json
│       │   └── [ ] ping.mp3 — 35108 bytes; blob 945eac5ec6c1ac3dc42d6518326ee03627305473; path: soundpacks/mouse/ping/ping.mp3
│       ├── vibrate/
│       │   ├── [ ] config.json — 633 bytes; blob 103c3756be6d9502bbf315bad28d80b9e7bac446; path: soundpacks/mouse/vibrate/config.json
│       │   └── [ ] vibrate.mp3 — 29584 bytes; blob 4bd2435eae2f265582adf3ba220f96b10ae071c5; path: soundpacks/mouse/vibrate/vibrate.mp3
│       └── wooden/
│           ├── [ ] config.json — 632 bytes; blob a1f10f3427a66babaaa89b09bae61803cb3812c8; path: soundpacks/mouse/wooden/config.json
│           └── [ ] wooden.mp3 — 50688 bytes; blob 1c648e98aabee6ab6694850be55d47d2df28eaf9; path: soundpacks/mouse/wooden/wooden.mp3
├── src/
│   ├── bin/
│   │   └── [ ] pack_convert.rs — 23687 bytes; blob d6a443954dc88508dbf5bd1946497657ab243a9a; path: src/bin/pack_convert.rs
│   ├── build_support/
│   │   └── [ ] old_webkit_colors.rs — 6635 bytes; blob 91720744e8183a791d73f34eb480be7830fded38; path: src/build_support/old_webkit_colors.rs
│   ├── components/
│   │   ├── [ ] app_info.rs — 3797 bytes; blob a8ec4e89eb0367ba5e66d01f36033ab47ed98a20; path: src/components/app_info.rs
│   │   ├── customize/
│   │   │   ├── [ ] background_tab.rs — 3342 bytes; blob 6e369370a50860c9689a21ce04fda4879d9a4676; path: src/components/customize/background_tab.rs
│   │   │   ├── [ ] colors_editor_modal.rs — 9013 bytes; blob 46d61425655015b3f61e2100ccc7ee159f1edd18; path: src/components/customize/colors_editor_modal.rs
│   │   │   ├── [ ] colors_tab.rs — 9445 bytes; blob c2b0a0247e46543b2456bcae10e940b8015bffb0; path: src/components/customize/colors_tab.rs
│   │   │   ├── [ ] current_theme_row.rs — 4167 bytes; blob 0a59436a792c7ce570fb3f10636664eb6726098e; path: src/components/customize/current_theme_row.rs
│   │   │   ├── [ ] customize_tabs.rs — 1927 bytes; blob b869a7f0261d1cb8d368eb409222653d42003bbf; path: src/components/customize/customize_tabs.rs
│   │   │   ├── [ ] logo_tab.rs — 6733 bytes; blob 45fa1267c879b522c4646e95f7cea28d31b48a17; path: src/components/customize/logo_tab.rs
│   │   │   ├── [ ] look_editor.rs — 23989 bytes; blob 133329e9021246a37cf7af19eb52071c9c1f3abd; path: src/components/customize/look_editor.rs
│   │   │   ├── [ ] mod.rs — 486 bytes; blob 4c0be36939d21277bf401a5b46a4b1e6915491a5; path: src/components/customize/mod.rs
│   │   │   ├── [ ] part_panel.rs — 4713 bytes; blob 7155b1ff10dcda2747818b9ac880d0677fc7d2fd; path: src/components/customize/part_panel.rs
│   │   │   ├── [ ] rename_modal.rs — 3084 bytes; blob 4236116a2d7424ae561cbe716cb638bf7b47b69a; path: src/components/customize/rename_modal.rs
│   │   │   ├── [ ] theme_card.rs — 12054 bytes; blob b6b0e3f571786c16801e797445d7a5b5bc415b82; path: src/components/customize/theme_card.rs
│   │   │   └── [ ] themes_tab.rs — 12528 bytes; blob 39d538b0bda20150df82e115bf9b4b39c10695a7; path: src/components/customize/themes_tab.rs
│   │   ├── [ ] debug_log_viewer.rs — 5419 bytes; blob 80f57c04b897d95032c7b7423ef3943cafd8ebf0; path: src/components/debug_log_viewer.rs
│   │   ├── [ ] device_selector.rs — 28854 bytes; blob 4e33d1cb856d3215e4e3deb60c36f0a6ec4da764; path: src/components/device_selector.rs
│   │   ├── [ ] dock.rs — 2828 bytes; blob 78f9ddc9d1cc3d97439f51ed478591ab6fe1de83; path: src/components/dock.rs
│   │   ├── [ ] header.rs — 9308 bytes; blob fbe76fec7a520a0dd075cadeae248778be103029; path: src/components/header.rs
│   │   ├── [ ] logo.rs — 9357 bytes; blob 7cc4c82d51c207acc09dd4bf4b23dc2b7f388ac4; path: src/components/logo.rs
│   │   ├── [ ] mod.rs — 276 bytes; blob 2d5670987d1757e3586ef768a299e53550624515; path: src/components/mod.rs
│   │   ├── pages/
│   │   │   ├── [ ] customize.rs — 1131 bytes; blob 83541d50e0150b3376c806aa2c4551b45f158d0d; path: src/components/pages/customize.rs
│   │   │   ├── [ ] home.rs — 8696 bytes; blob 00a216b5c13cba34fd9f3fce94a8bc10d1a8e1d7; path: src/components/pages/home.rs
│   │   │   ├── [ ] mod.rs — 232 bytes; blob 0a64070293fb0b3309ac55d49e81cbbfba39a8b8; path: src/components/pages/mod.rs
│   │   │   ├── [ ] mood.rs — 16500 bytes; blob 37f2c55aa2850b094d317a036bb9ff0bbb05b089; path: src/components/pages/mood.rs
│   │   │   ├── [ ] settings.rs — 19551 bytes; blob b9d438a0df3a1401b707a84be5fa18c4d342f1f8; path: src/components/pages/settings.rs
│   │   │   └── [ ] soundpacks.rs — 5311 bytes; blob 5b055b53aeeef0c3b92bbf8ebcfda3d606ada29a; path: src/components/pages/soundpacks.rs
│   │   ├── [ ] soundpack_selector.rs — 19364 bytes; blob 99ae1e8b60ebbcda7f5f9997927dd3532448be44; path: src/components/soundpack_selector.rs
│   │   ├── [ ] theme_share.rs — 9679 bytes; blob 8d74ace640e5053ca4eadf626d264c9e5c49aa2e; path: src/components/theme_share.rs
│   │   ├── [ ] titlebar.rs — 3039 bytes; blob 1c903eb4162b728ab620c1a3dfd224089ad1bce3; path: src/components/titlebar.rs
│   │   ├── ui/
│   │   │   ├── [ ] collapse.rs — 5291 bytes; blob ce0f4ddd167463ded6e282a9c92b7cbd79aef17c; path: src/components/ui/collapse.rs
│   │   │   ├── [ ] color_picker.rs — 14159 bytes; blob ff3073161445dbf37351ab5d16acf70d6681443c; path: src/components/ui/color_picker.rs
│   │   │   ├── [ ] confirm_delete_modal.rs — 2015 bytes; blob 670ec2c96e580bd2203f4791d12361e4c0212cdc; path: src/components/ui/confirm_delete_modal.rs
│   │   │   ├── [ ] confirm_modal.rs — 987 bytes; blob 54373a9d9c9019340b017640725547ed8731ebfe; path: src/components/ui/confirm_modal.rs
│   │   │   ├── [ ] fill_field.rs — 2179 bytes; blob 19c87e11959438467e4f241490bcf3e459e72f7e; path: src/components/ui/fill_field.rs
│   │   │   ├── [ ] image_picker.rs — 3928 bytes; blob 8febbca93e73b4fd5d01ef9af98b288f7b8372e2; path: src/components/ui/image_picker.rs
│   │   │   ├── [ ] library_install_modal.rs — 10176 bytes; blob da396499c8b6f0334b6f94311ed6f03b422e7f3b; path: src/components/ui/library_install_modal.rs
│   │   │   ├── [ ] mod.rs — 1002 bytes; blob 69767e9c41cddc91cef3da6bdd6aaa87f75878ad; path: src/components/ui/mod.rs
│   │   │   ├── [ ] pack_cover.rs — 3858 bytes; blob 64717b415f8b10178e28ecdb30f6780b58bac5a9; path: src/components/ui/pack_cover.rs
│   │   │   ├── [ ] page_header.rs — 847 bytes; blob f32f4fb97b535ca2e68153e79fb85807231668ac; path: src/components/ui/page_header.rs
│   │   │   ├── [ ] popover_dropdown.rs — 0 bytes; blob e69de29bb2d1d6434b8b29ae775ad8c2e48c5391; path: src/components/ui/popover_dropdown.rs
│   │   │   ├── [ ] progress_step.rs — 3340 bytes; blob 3394f0b9ccc928620235b325e5717ffeafbbb211; path: src/components/ui/progress_step.rs
│   │   │   ├── [ ] soundpack_import_modal.rs — 19877 bytes; blob 9bd9fb49611fc7839bbec9a4e48fcf5968184ec9; path: src/components/ui/soundpack_import_modal.rs
│   │   │   ├── [ ] soundpack_manager.rs — 10622 bytes; blob 0b20bc62136c3e19089628c33309161b1a2f827f; path: src/components/ui/soundpack_manager.rs
│   │   │   ├── [ ] soundpack_table.rs — 17908 bytes; blob 14ac75d9024d905d7c8cc14df3e9f3db08c4bc62; path: src/components/ui/soundpack_table.rs
│   │   │   ├── [ ] theme_import_modal.rs — 26587 bytes; blob 42855c09ce2657ec47da5eee657247853b91bc47; path: src/components/ui/theme_import_modal.rs
│   │   │   ├── [ ] toast.rs — 3940 bytes; blob dbe89de519f518638c9e89952ef612d24c7d8c8f; path: src/components/ui/toast.rs
│   │   │   └── [ ] toggler.rs — 1741 bytes; blob 91664a386babf4299adfe1eefa71ebba2ef1c5bb; path: src/components/ui/toggler.rs
│   │   ├── [ ] update_button.rs — 7401 bytes; blob f2a06a62c0f254b387e3a210a33e51b85aae23be; path: src/components/update_button.rs
│   │   ├── [ ] volume_slider.rs — 6233 bytes; blob a3f0279a9bf33bfc190ea1be00a09fdbb462a039; path: src/components/volume_slider.rs
│   │   └── [ ] window_controller.rs — 22561 bytes; blob f93ebd29cbfca5d955069289fbeb59c263005412; path: src/components/window_controller.rs
│   ├── libs/
│   │   ├── audio/
│   │   │   ├── [ ] audio_context.rs — 4479 bytes; blob 1de177ef539b3e0aafa49b53c2d3c950f1ca81d9; path: src/libs/audio/audio_context.rs
│   │   │   ├── [ ] engine.rs — 45839 bytes; blob c5cb35e7c8375d7394b539743a5a4fc80d32ee46; path: src/libs/audio/engine.rs
│   │   │   ├── [ ] mod.rs — 267 bytes; blob 6c69e8145c7746f3bd12685e34877658b726b054; path: src/libs/audio/mod.rs
│   │   │   ├── [ ] resampler.rs — 7803 bytes; blob 5b54e8e2a6bf18a0f6f291680162c217300d7393; path: src/libs/audio/resampler.rs
│   │   │   └── [ ] soundpack_loader.rs — 54373 bytes; blob b9ca00470015ff1373d47a34e641d8a50184df33; path: src/libs/audio/soundpack_loader.rs
│   │   ├── [x] bootstrap.rs — 14913 bytes; blob 32e2295f3bd0cfbd7950073d8e5c9c76f5708967; path: src/libs/bootstrap.rs
│   │   ├── [ ] cli_args.rs — 9533 bytes; blob 90d1856daa832f50fddc7de0ea06d5f97b893d44; path: src/libs/cli_args.rs
│   │   ├── [ ] console_attach.rs — 6760 bytes; blob 3e31d30a24a75e3f3dd700e0057ae45aae79dc98; path: src/libs/console_attach.rs
│   │   ├── [ ] device_manager.rs — 19604 bytes; blob a64f078a42e49db50b60590c774799ef2d5361f5; path: src/libs/device_manager.rs
│   │   ├── [x] evdev_input_listener.rs — 30223 bytes; blob b95a9e4664ed1b84fb491e9f19406f91e72ae8c5; path: src/libs/evdev_input_listener.rs
│   │   ├── [ ] file_server.rs — 0 bytes; blob e69de29bb2d1d6434b8b29ae775ad8c2e48c5391; path: src/libs/file_server.rs
│   │   ├── [x] focused_input_listener.rs — 8804 bytes; blob 9ddc86f05b5f82b3934fcc378e31a02ee7761f3c; path: src/libs/focused_input_listener.rs
│   │   ├── [ ] headless.rs — 14824 bytes; blob 69811943d9d54d8364991704db4ef85b160cf477; path: src/libs/headless.rs
│   │   ├── [ ] input_device_manager.rs — 19101 bytes; blob 0507fff324e2755072b101655308967dfc8640d3; path: src/libs/input_device_manager.rs
│   │   ├── [x] input_listener.rs — 15877 bytes; blob 13cb0f87694a794cdb771159d70eee4de901e7fa; path: src/libs/input_listener.rs
│   │   ├── [ ] input_manager.rs — 1870 bytes; blob d67a2c4fdb5ab346c5a563364b293118e9d286e3; path: src/libs/input_manager.rs
│   │   ├── [x] input_worker.rs — 4719 bytes; blob 53f1482171bfdddbab96b33a708a2dcf22ab34b5; path: src/libs/input_worker.rs
│   │   ├── [x] input_worker_host.rs — 28941 bytes; blob c74f014b125174d106d843ac7817befe284af316; path: src/libs/input_worker_host.rs
│   │   ├── [x] mic_activity.rs — 3728 bytes; blob 17a29887bcb73a093bcabf6679e5d011ce6299f5; path: src/libs/mic_activity.rs
│   │   ├── mic_activity/
│   │   │   ├── [x] linux.rs — 9567 bytes; blob 68061a925700b66545d84328d5a56d92979a73e2; path: src/libs/mic_activity/linux.rs
│   │   │   ├── [x] macos.rs — 6437 bytes; blob af9465967c6e0866134ae33acca821204ef8d545; path: src/libs/mic_activity/macos.rs
│   │   │   └── [x] windows.rs — 3364 bytes; blob 581cf0f5dea9816cc4043b7b4c4719ba840d1a01; path: src/libs/mic_activity/windows.rs
│   │   ├── [ ] mod.rs — 1299 bytes; blob dad59978f31203e833dacb56a11aa7132e7700f2; path: src/libs/mod.rs
│   │   ├── [ ] native_window.rs — 7916 bytes; blob bd67c596a3d3cd9206a0c002e17dacd59ccc678b; path: src/libs/native_window.rs
│   │   ├── [x] permissions.rs — 39484 bytes; blob f030058958c1e473315948fdf44624f375a4a743; path: src/libs/permissions.rs
│   │   ├── [ ] protocol.rs — 11209 bytes; blob ddc08a89567de0a12ccad20d4f829dd2d2585014; path: src/libs/protocol.rs
│   │   ├── [x] rawinput_listener.rs — 34726 bytes; blob e30e985c15676d3b7934fb19210299c63b1ce206; path: src/libs/rawinput_listener.rs
│   │   ├── [ ] routes.rs — 16022 bytes; blob d892f7de79be583febe34bd884fa517b2175c6fb; path: src/libs/routes.rs
│   │   ├── [ ] single_instance.rs — 22810 bytes; blob 9c5e6c2cc91fec4dec01548b3fc097c82f3db47b; path: src/libs/single_instance.rs
│   │   ├── [ ] single_instance_linux.rs — 5676 bytes; blob 6a3eebe02e0cd3c939b723711ab70231bf93e218; path: src/libs/single_instance_linux.rs
│   │   ├── [ ] theme.rs — 2183 bytes; blob a648824b0fc150edaaa84e0489b97ee834b03c26; path: src/libs/theme.rs
│   │   ├── [ ] trace.rs — 1365 bytes; blob cb17e364f0049eeba805c4a6b023975ab5e4c568; path: src/libs/trace.rs
│   │   ├── [ ] tray.rs — 24206 bytes; blob 4c31b258342aec88245bd3f58ff82d8c253453cc; path: src/libs/tray.rs
│   │   ├── [ ] tray_service.rs — 1422 bytes; blob ec6793bfbac01fd5b2d2f4038f025b8a4fcce5db; path: src/libs/tray_service.rs
│   │   ├── [ ] ui.rs — 28484 bytes; blob 11b85b39edf6874b2f28b5d8a10e0b5ff9377a60; path: src/libs/ui.rs
│   │   ├── [ ] window_bounds.rs — 17346 bytes; blob be69a73c17d93726cf0d9d6f411f14d77d2579b8; path: src/libs/window_bounds.rs
│   │   └── [ ] window_manager.rs — 2567 bytes; blob 53deb1bd0cadaa24859026c802a4bc4765f3516b; path: src/libs/window_manager.rs
│   ├── [x] main.rs — 17441 bytes; blob 63323961f3a0a005c2187e3fcf82db4f96234015; path: src/main.rs
│   ├── state/
│   │   ├── [ ] ambiance.rs — 39568 bytes; blob ad35ee13ff7e6f861c91b879a31eeb2e49f7b728; path: src/state/ambiance.rs
│   │   ├── [ ] app.rs — 6612 bytes; blob 27ad7f67a454b0dfa953004ada1abd662d870cbc; path: src/state/app.rs
│   │   ├── [x] config.rs — 54233 bytes; blob b3b1238a04d04d73cec4952ad6ee7e0cd86f1d1b; path: src/state/config.rs
│   │   ├── [x] config_writer.rs — 23993 bytes; blob 09e77d77c2c7ca1300ee39338a6fa3f8f73c7fc0; path: src/state/config_writer.rs
│   │   ├── [ ] keyboard.rs — 686 bytes; blob 18774cd3e6460eb45b71e7a80db86cbeea5631a1; path: src/state/keyboard.rs
│   │   ├── [ ] manifest.rs — 5039 bytes; blob 6d71c06dcc3991f404c5b45590c64ac6b33ae280; path: src/state/manifest.rs
│   │   ├── [ ] mod.rs — 205 bytes; blob 7c651a762bf836951739c0fe2eec9ba138281972; path: src/state/mod.rs
│   │   ├── [ ] paths.rs — 66578 bytes; blob 0653ab0b60958e4dee83cde0808341c37e4ccc18; path: src/state/paths.rs
│   │   ├── [ ] rodio_music.rs — 0 bytes; blob e69de29bb2d1d6434b8b29ae775ad8c2e48c5391; path: src/state/rodio_music.rs
│   │   ├── [ ] saved_themes.rs — 42002 bytes; blob e4c4d281e3ee4b6e821cee5a0a05ac94773a5a5d; path: src/state/saved_themes.rs
│   │   ├── [ ] soundpack.rs — 15598 bytes; blob 3dda25c7117336b27a2d92533cecb53409df1585; path: src/state/soundpack.rs
│   │   ├── [ ] soundpack_library.rs — 9413 bytes; blob 303dd2b7a49353517c794b6ff70fabbb62b7941f; path: src/state/soundpack_library.rs
│   │   └── [ ] themes.rs — 16044 bytes; blob 9119cd1491bce47ef40fd6740ab799d31cde93f6; path: src/state/themes.rs
│   └── utils/
│       ├── [ ] auto_startup.rs — 16679 bytes; blob 4664523b91184d64349c71e385ebca28f8dcdec1; path: src/utils/auto_startup.rs
│       ├── [ ] auto_updater.rs — 61546 bytes; blob 19b0c6057652978c961ab4cf045c1880df9f8715; path: src/utils/auto_updater.rs
│       ├── [ ] checksum.rs — 1109 bytes; blob 16158552a2a2cbec29632b03d3b5e7eaa5ea13ea; path: src/utils/checksum.rs
│       ├── [ ] config.rs — 12767 bytes; blob 3984e2781016a85db57cf6b77f72672a78972e1f; path: src/utils/config.rs
│       ├── [ ] config_converter.rs — 82644 bytes; blob 43b5e7ea234cc6685fa2e501733ad0f04d644058; path: src/utils/config_converter.rs
│       ├── [ ] constants.rs — 1358 bytes; blob d0eec70f5c98ba70a6808c8768b61f558408dca4; path: src/utils/constants.rs
│       ├── [ ] custom_images.rs — 39464 bytes; blob ad8c925fcaf605ead3de063285f618abc400c0ef; path: src/utils/custom_images.rs
│       ├── [ ] data.rs — 3085 bytes; blob e28676d7963a0afaafbdba3eac76c798151b2457; path: src/utils/data.rs
│       ├── [ ] deep_link.rs — 24386 bytes; blob e922747fd9e2101ff91f97715345563aca5b16af; path: src/utils/deep_link.rs
│       ├── [ ] delay.rs — 402 bytes; blob e492bb80f7e7aee493a82a1989fe084a1f2c0390; path: src/utils/delay.rs
│       ├── [ ] legacy_migration.rs — 17600 bytes; blob 032d4ebc2e89ad909528a552754c02451c283482; path: src/utils/legacy_migration.rs
│       ├── [ ] library_client.rs — 15980 bytes; blob 86c62a39d2b61d3474744c2216404a816785ee75; path: src/utils/library_client.rs
│       ├── [ ] log_buffer.rs — 35909 bytes; blob 1b1cfd51b07e797178b9aba6b374a58121842a1e; path: src/utils/log_buffer.rs
│       ├── [x] logger.rs — 3797 bytes; blob 66ded2e921da1e1cd50c6e43f5ab200bef484b89; path: src/utils/logger.rs
│       ├── [ ] look_undo.rs — 7029 bytes; blob f8394e41cbd794bfb8116613c7d4a0d46cde4461; path: src/utils/look_undo.rs
│       ├── [ ] mod.rs — 586 bytes; blob 6db839a2afc400655aa0f3148635dea9a586e7a2; path: src/utils/mod.rs
│       ├── [ ] mood_sounds.rs — 11355 bytes; blob fade8c486624c069fd444899b4647b85f935bddf; path: src/utils/mood_sounds.rs
│       ├── [ ] notice.rs — 3151 bytes; blob 751a0553fdea4ef45462c68397d5540bcd751ffa; path: src/utils/notice.rs
│       ├── [ ] path.rs — 3231 bytes; blob 356bc01f3e7e058677c6feb0b80163445a3a2c21; path: src/utils/path.rs
│       ├── [ ] platform.rs — 1057 bytes; blob 83676e90a07acf3e43e49d1b9c869090751b9c5a; path: src/utils/platform.rs
│       ├── [ ] soundpack.rs — 11325 bytes; blob 3c84014a159e5d3d413457e5f6d22e7ac9cfef78; path: src/utils/soundpack.rs
│       ├── [ ] soundpack_installer.rs — 40802 bytes; blob 295fa3c6e3edc2ea247f77a3e884b9687ad40325; path: src/utils/soundpack_installer.rs
│       ├── [ ] soundpack_validator.rs — 34810 bytes; blob f927caaada3c24a7ef101ae689d7d7978d83e348; path: src/utils/soundpack_validator.rs
│       ├── [ ] spacing.rs — 566 bytes; blob dcbf90d20c26831e3632a41b520d77784ae908df; path: src/utils/spacing.rs
│       ├── [ ] starter_themes.rs — 11860 bytes; blob 8c33c4541a8c35c6718bbbeb75fccb54e446750d; path: src/utils/starter_themes.rs
│       ├── [x] telemetry.rs — 15806 bytes; blob 915468d09f1672ccce6155ea1aad57a78f2e7cf5; path: src/utils/telemetry.rs
│       ├── [ ] theme.rs — 4780 bytes; blob 1c1d8a4db1e677cb3874c5ce65b9e332b1f568c2; path: src/utils/theme.rs
│       ├── [ ] theme_library.rs — 71485 bytes; blob 79faa809bb30e61933caf66412c6a5da1802372c; path: src/utils/theme_library.rs
│       ├── [ ] theme_share.rs — 118693 bytes; blob 84505c2ecea8b409723894b38aac3ef8b6b0a38a; path: src/utils/theme_share.rs
│       ├── theme_share/
│       │   ├── fixtures/
│       │   │   ├── [ ] .gitattributes — 107 bytes; blob 4f819ba2afeee6f49e40c75a01d6f6a55a4792c6; path: src/utils/theme_share/fixtures/.gitattributes
│       │   │   └── v1/
│       │   │       ├── [ ] README.md — 5143 bytes; blob 50b9e12a1842b10e82633b6d11bce4467b72b335; path: src/utils/theme_share/fixtures/v1/README.md
│       │   │       ├── [ ] background-color-only.expected.json — 2153 bytes; blob 0707f57b06bb585ec331b70e68ce78868c590a1f; path: src/utils/theme_share/fixtures/v1/background-color-only.expected.json
│       │   │       ├── [ ] background-color-only.mvtheme — 302 bytes; blob 75c6b8016d2d1383d05d84a2e4e031c36c26c8c2; path: src/utils/theme_share/fixtures/v1/background-color-only.mvtheme
│       │   │       ├── [ ] built-in-plain.expected.json — 1737 bytes; blob abd42ec0d85db7ee5555a01582ed5b401a000f64; path: src/utils/theme_share/fixtures/v1/built-in-plain.expected.json
│       │   │       ├── [ ] built-in-plain.mvtheme — 200 bytes; blob c35c36a6789c75c033725390d9484fd8ab34e3e7; path: src/utils/theme_share/fixtures/v1/built-in-plain.mvtheme
│       │   │       ├── [ ] custom-full.expected.json — 5020 bytes; blob 1498fcd959b8e8a44bf34d1b8cce77fc6ca8993e; path: src/utils/theme_share/fixtures/v1/custom-full.expected.json
│       │   │       ├── [ ] custom-full.mvtheme — 2359 bytes; blob 0038f4d7a4a60d33e4c2e23dd09a13598b9881a2; path: src/utils/theme_share/fixtures/v1/custom-full.mvtheme
│       │   │       ├── [ ] library-rewritten.expected.json — 3100 bytes; blob 0304dfc352cd1fcd0d36ed19cff0bfc9ce9b60f8; path: src/utils/theme_share/fixtures/v1/library-rewritten.expected.json
│       │   │       ├── [ ] library-rewritten.mvtheme — 661 bytes; blob 344a3c2bb0a3d40698aa4d4ef92db78beac5c4fc; path: src/utils/theme_share/fixtures/v1/library-rewritten.mvtheme
│       │   │       ├── [ ] logo-colors-only.expected.json — 2556 bytes; blob a6b4d51dedc9661706fbb640bef3fd05b10ea31a; path: src/utils/theme_share/fixtures/v1/logo-colors-only.expected.json
│       │   │       ├── [ ] logo-colors-only.mvtheme — 347 bytes; blob 75a2fe55df74bed365538e3029bd59a49ff5feeb; path: src/utils/theme_share/fixtures/v1/logo-colors-only.mvtheme
│       │   │       ├── [ ] older-empty-colors.expected.json — 2929 bytes; blob d8f0274d718a80099c69dffaef9dbe4a48abe4f3; path: src/utils/theme_share/fixtures/v1/older-empty-colors.expected.json
│       │   │       ├── [ ] older-empty-colors.mvtheme — 305 bytes; blob 6e203c345eb5ac9bacecff5d588461776b875c11; path: src/utils/theme_share/fixtures/v1/older-empty-colors.mvtheme
│       │   │       ├── [ ] unknown-fields.expected.json — 2936 bytes; blob 3bdb74aa4a3977af61d05b1e1aa263b32a6bf505; path: src/utils/theme_share/fixtures/v1/unknown-fields.expected.json
│       │   │       └── [ ] unknown-fields.mvtheme — 608 bytes; blob a88b2a917f6da11e7e48d08283dc8610f9cb386f; path: src/utils/theme_share/fixtures/v1/unknown-fields.mvtheme
│       │   ├── [ ] preview.rs — 13521 bytes; blob c42c763b272d410e253259c4e5f190f5efe1fa8a; path: src/utils/theme_share/preview.rs
│       │   └── [ ] wire_v1.rs — 8025 bytes; blob 91c9aa590f52ddc4e42a1d4aa5ef8e1229347f75; path: src/utils/theme_share/wire_v1.rs
│       ├── [ ] time.rs — 1679 bytes; blob 8a4e7aa5c7188c6bd4bce19516705c680b83ec71; path: src/utils/time.rs
│       └── [ ] update_installer.rs — 24358 bytes; blob 32b5dca7c99ac9ebebf96656c7cfb51677848765; path: src/utils/update_installer.rs
├── [ ] style.css — 251 bytes; blob 0cd4d329ec0297c969dd9bca8c12ef3a1552ae16; path: style.css
└── [ ] tailwind.config.js — 436 bytes; blob 50affb0e1588433e900be7c85014d6ab95330e13; path: tailwind.config.js
```
