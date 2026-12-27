//! Voltex Launcher core library.
//!
//! All Minecraft logic lives here (Rust); the React front end only renders what
//! these commands return and listens to progress events.

mod accounts;
mod commands;
mod error;
mod exclusive;
mod events;
mod java;
mod java_runtime;
mod mods;
mod profiles;
mod minecraft;
mod net;
mod paths;
mod playtime;
mod proc;
mod settings;
mod system;
mod updater;

use commands::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            mods::search_mods,
            mods::install_mod,
            mods::remove_mod,
            mods::install_voltex_hud,
            mods::voltex_hud_available,
            mods::list_profiles,
            mods::create_profile,
            mods::delete_profile,
            mods::set_active_profile,
            commands::save_settings,
            commands::get_system_info,
            commands::get_app_info,
            commands::list_versions,
            commands::get_version_detail,
            commands::get_installed_versions,
            commands::install_version,
            commands::cancel_install,
            commands::detect_java,
            commands::get_java_requirement,
            commands::open_game_dir,
            commands::open_config_dir,
            commands::check_for_update,
            commands::install_update,
            commands::open_release_page,
            commands::launch_game,
            commands::list_accounts,
            commands::add_account,
            commands::set_active_account,
            commands::remove_account,
            commands::stop_game,
            commands::get_playtime,
            exclusive::list_exclusive_versions,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Voltex Launcher");
}
