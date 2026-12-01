use crate::components::customize::look_editor::{ use_look_editor, Card };
use crate::components::ui::{ Collapse, PageHeader, Toggler };
use crate::components::device_selector::AudioOutputSelector;
use crate::libs::AudioContext;
use crate::libs::theme::{ use_theme, BuiltInTheme, Theme };
use crate::libs::tray_service::request_tray_update;
use crate::utils::config::use_config;
use crate::utils::constants::{ APP_NAME_DISPLAY, APP_NAME };
use dioxus::prelude::*;
use lucide_dioxus::{ Heart, Settings };
use std::sync::Arc;

/// Where the app's icon lives while its window is hidden.
const TRAY_NAME: &str = if cfg!(target_os = "macos") { "menu bar" } else { "tray" };

#[component]
pub fn SettingsPage() -> Element {
    // Use shared config hook
    let (config, update_config) = use_config();
    let look_editor = use_look_editor();

    // Mute/volume changes must reach the audio engine thread, which caches
    // these flags in its own state - a config write alone does not move them.
    let audio_ctx = use_context::<Arc<AudioContext>>();

    // Use computed signals that always reflect current config state
    let enable_volume_boost = use_memo(move || config().enable_volume_boost);
    let auto_start = use_memo(move || config().auto_start);
    let start_minimized = use_memo(move || config().start_minimized);
    let start_hidden = use_memo(move || config().start_hidden);
    let floating_dock = use_memo(move || config().floating_dock);
    let play_on_screen_keyboard = use_memo(move || config().play_on_screen_keyboard);
    let mute_while_mic_in_use = use_memo(move || config().mute_while_mic_in_use);
    let mute_mood_with_sounds = use_memo(move || config().mute_mood_with_sounds);
    let enable_telemetry = use_memo(move || config().enable_telemetry);

    let current_version = crate::utils::constants::APP_VERSION;

    // Theme state - use theme context (initialized in Layout component)
    let mut theme = use_theme();
    rsx! {
      div { class: "", // Page header
        PageHeader {
          title: "Settings".to_string(),
          subtitle: format!("Config your {} experience.", APP_NAME_DISPLAY),
          icon: Some(rsx! {
            Settings { class: "w-8 h-8 mx-auto" }
          }),
        }

        // Settings sections
        div { class: "space-y-4",
          // General Settings Section
          Collapse {
            title: "General".to_string(),
            group_name: "setting-accordion".to_string(),
            default_open: true,
            content_class: "collapse-content text-sm",
            children: rsx! {
              div { class: "{crate::utils::spacing::SECTION_SPACING_LG}",
                // "Enable all sounds" lives on the Home page now, next to the
                // volume sliders it affects.
                // Volume Boost
                Toggler {
                  title: "Volume boost (200% max)".to_string(),
                  description: Some(
                      "Allow volume sliders to go up to 200%. May cause audio distortion at high levels."
                          .to_string(),
                  ),
                  checked: enable_volume_boost(),
                  on_change: {
                      let update_config = update_config.clone();
                      move |new_value: bool| {
                          update_config(
                              Box::new(move |config| {
                                  config.enable_volume_boost = new_value;
                                  if !new_value {
                                      if config.volume > 1.0 {
                                          config.volume = 1.0;
                                      }
                                      if config.mouse_volume > 1.0 {
                                          config.mouse_volume = 1.0;
                                      }
                                  }
                              }),
                          );
                      }
                  },
                }
                // Mute while the microphone is in use
                Toggler {
                  title: "Mute while the microphone is in use".to_string(),
                  description: Some(
                      format!(
                          "{} goes quiet during calls and recordings, and comes back when your microphone is free.",
                          APP_NAME,
                      ),
                  ),
                  checked: mute_while_mic_in_use(),
                  on_change: {
                      let update_config = update_config.clone();
                      move |new_value: bool| {
                          update_config(
                              Box::new(move |config| {
                                  config.mute_while_mic_in_use = new_value;
                              }),
                          );
                      }
                  },
                }
                // Mute Mood along with the app
                Toggler {
                  title: "Mute Mood with your keyboard and mouse".to_string(),
                  description: Some(
                      "When you mute Mechvibes from the tray, with Ctrl+Alt+M or during a call, the Mood sounds go quiet too."
                          .to_string(),
                  ),
                  checked: mute_mood_with_sounds(),
                  on_change: {
                      let update_config = update_config.clone();
                      move |new_value: bool| {
                          update_config(
                              Box::new(move |config| {
                                  config.mute_mood_with_sounds = new_value;
                              }),
                          );
                          crate::state::ambiance::set_mood_follows_mute(new_value);
                      }
                  },
                }
                // Auto Start
                Toggler {
                  title: "Start at login".to_string(),
                  description: Some(format!("Automatically start {} when you log in", APP_NAME)),
                  checked: auto_start(),
                  on_change: {
                      let update_config = update_config.clone();
                      move |new_value: bool| {
                          update_config(
                              Box::new(move |config| {
                                  config.auto_start = new_value;
                              }),
                          );
                          // Persist the preference to disk now, before the login item is
                          // touched.
                          crate::state::config_writer::flush_to_disk();
                          spawn(async move {
                              match crate::utils::auto_startup::set_auto_startup(new_value) {
                                  Ok(_) => {
                                      let status = if new_value { "enabled" } else { "disabled" };
                                      crate::always_print!("✅ Auto startup {}", status);
                                  }
                                  Err(e) => {
                                      crate::always_eprint!("❌ Failed to set auto startup: {}", e);
                                      // macOS: registration can fail (not running from an
                                      // app bundle, or the user must approve it under Login
                                      // Items). Don't leave the toggle on for a login item
                                      // that does not exist.
                                      #[cfg(target_os = "macos")]
                                      if new_value {
                                          crate::state::config_writer::apply(|config| {
                                              config.auto_start = false;
                                          });
                                          crate::state::config_writer::flush_to_disk();
                                      }
                                  }
                              }
                          });
                      }
                  },
                }
                // Start Minimized (only show when auto start is enabled, and
                // not when every start is hidden anyway)
                if auto_start() && !start_hidden() {
                  Toggler {
                    title: "Start minimized to tray".to_string(),
                    description: Some("When starting at login, open minimized to the system tray".to_string()),
                    checked: start_minimized(),
                    on_change: {
                        let update_config = update_config.clone();
                        move |new_value: bool| {
                            update_config(
                                Box::new(move |config| {
                                    config.start_minimized = new_value;
                                }),
                            );
                            crate::state::config_writer::flush_to_disk();
                            spawn(async move {
                                if crate::state::config_writer::current().auto_start {
                                    match crate::utils::auto_startup::set_auto_startup(true) {
                                        Ok(_) => {
                                            let status = if new_value {
                                                "with minimized flag"
                                            } else {
                                                "without minimized flag"
                                            };
                                            crate::always_print!("✅ Auto startup updated {}", status);
                                        }
                                        Err(e) => {
                                            crate::always_eprint!("❌ Failed to update auto startup: {}", e);
                                        }
                                    }
                                }
                            });
                        }
                    },
                  }
                }
                // Start Hidden: every start, not only at login
                Toggler {
                  title: format!("Start hidden in the {}", TRAY_NAME),
                  description: Some(
                      format!(
                          "Every time {} starts, it plays sounds in the background with its window hidden. Click the {} icon or open {} again to show it.",
                          APP_NAME,
                          TRAY_NAME,
                          APP_NAME,
                      ),
                  ),
                  checked: start_hidden(),
                  on_change: {
                      let update_config = update_config.clone();
                      move |new_value: bool| {
                          update_config(
                              Box::new(move |config| {
                                  config.start_hidden = new_value;
                              }),
                          );
                      }
                  },
                }
                // Floating dock: the bottom bar as a pill
                Toggler {
                  title: "Floating dock".to_string(),
                  description: Some(
                      "Show the bottom bar as a floating pill instead of a full-width bar."
                          .to_string(),
                  ),
                  checked: floating_dock(),
                  on_change: {
                      let update_config = update_config.clone();
                      move |new_value: bool| {
                          update_config(
                              Box::new(move |config| {
                                  config.floating_dock = new_value;
                              }),
                          );
                      }
                  },
                }
              }
            },
          }
          // Devices Section
          Collapse {
            title: "Devices".to_string(),
            group_name: "setting-accordion".to_string(),
            content_class: "collapse-content text-sm",
            children: rsx! {
              div { class: "space-y-2",
                // Audio Output Device
                AudioOutputSelector {}
                // Keys sent by software: on-screen keyboards, macro tools
                if cfg!(target_os = "windows") {
                  Toggler {
                    title: "Play on-screen keyboards".to_string(),
                    description: Some(
                        "Also play keys typed on an on-screen keyboard or sent by apps like AutoHotkey. Leave it off if you type with Telex or another input method that corrects words as you type."
                            .to_string(),
                    ),
                    checked: play_on_screen_keyboard(),
                    on_change: {
                        let update_config = update_config.clone();
                        move |new_value: bool| {
                            update_config(
                                Box::new(move |config| {
                                    config.play_on_screen_keyboard = new_value;
                                }),
                            );
                            #[cfg(target_os = "windows")]
                            crate::libs::input_worker_host::notify_config_changed();
                        }
                    },
                  }
                }
                // Device Information
                div { class: "text-xs mt-2 text-base-content/70",
                  "Device changes apply immediately — no restart needed. If audio ever stops working (e.g. after unplugging a device), restarting the app can help."
                }
              }
            },
          }
          // Privacy Section (only present in telemetry-enabled builds)
          if cfg!(feature = "telemetry") {
            Collapse {
            title: "Privacy".to_string(),
            group_name: "setting-accordion".to_string(),
            content_class: "collapse-content text-sm",
            children: rsx! {
              div { class: "{crate::utils::spacing::SECTION_SPACING_LG}",
                Toggler {
                  title: "Share anonymous usage stats".to_string(),
                  description: Some(
                      "Sends one anonymous ping when the app starts, containing only your OS and app version. Never your keystrokes or any personal data."
                          .to_string(),
                  ),
                  checked: enable_telemetry(),
                  on_change: {
                      let update_config = update_config.clone();
                      move |new_value: bool| {
                          update_config(
                              Box::new(move |config| {
                                  config.enable_telemetry = new_value;
                              }),
                          );
                      }
                  },
                }
              }
            },
            }
          }
          // App info Section
          Collapse {
            title: "App info".to_string(),
            group_name: "setting-accordion".to_string(),
            content_class: "collapse-content text-sm",
            children: rsx! {
              crate::components::app_info::AppInfoDisplay {}
            },
          }
          // Debug Section
          //
          // `lazy_children` is required, not cosmetic: this Collapse is a CSS
          // accordion, so without it the viewer's poll loop would be mounted
          // and running for every user whether or not they ever open Debug.
          Collapse {
            title: "Debug".to_string(),
            group_name: "setting-accordion".to_string(),
            content_class: "collapse-content text-sm",
            lazy_children: true,
            children: rsx! {
              crate::components::debug_log_viewer::DebugLogViewer {}
            },
          }
          // Danger Zone Section
          Collapse {
            title: "Danger zone".to_string(),
            group_name: "setting-accordion".to_string(),
            title_class: "collapse-title font-semibold text-error",
            variant: "border border-base-300 bg-base-200",
            content_class: "collapse-content text-sm",
            children: rsx! {
              p { class: "mb-4 text-base-content/70",
                "Reset all settings to their default values. This action cannot be undone."
              }
              div { class: " justify-start",
                button {
                  class: "btn btn-error btn-soft btn-sm",
                  onclick: {
                      let update_config = update_config.clone();
                      let audio_ctx = audio_ctx.clone();
                      let look_editor = look_editor.clone();
                      move |_| {
                          // The Default theme, as its card puts it on: the look
                          // on screen is saved as a theme first, and the logo
                          // and background settings wait for later.
                          if look_editor.apply_card(&Card::Default).is_ok() {
                              theme.set(Theme::BuiltIn(BuiltInTheme::System));
                          }
                          // Push the audio-affecting defaults through the
                          // engine as well, otherwise a reset would restore
                          // the config but leave the running engine muted /
                          // at the old volume until the next restart.
                          audio_ctx.set_sound_enabled(true);
                          audio_ctx.set_volume(1.0);
                          update_config(
                              Box::new(|config| {
                                  config.volume = 1.0;
                                  config.enable_sound = true;
                                  config.enable_volume_boost = false;
                                  config.auto_start = false;
                              }),
                          );
                          request_tray_update();
                      }
                  },
                  "Reset to Defaults"
                }
              }
            },
          }
          // Footer: app name, version and credits
          div { class: "text-center space-y-2 mt-8 pb-4",
            div { class: "text-sm text-base-content/70 font-bold",
              "{APP_NAME_DISPLAY} (v{current_version})"
            }
            div { class: "text-xs leading-relaxed text-base-content/50",
              span { "Made with " }
              Heart { class: "inline w-3.5 h-3.5 -mt-1 text-primary/70 fill-primary/30" }
              span { " by " }
              a {
                href: "https://github.com/hainguyents13/mechvibes",
                target: "_blank",
                class: "link ",
                "hainguyents13"
              }
              br {}
              " and "
              a {
                href: "https://github.com/hainguyents13/mechvibes/graphs/contributors?all=1",
                target: "_blank",
                class: "link ",
                "these awesome people"
              }
            }
          }
        }
      }
    }
}
