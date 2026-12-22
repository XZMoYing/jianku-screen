pub use cap_cli_install::CliInstallStatus;

#[tauri::command]
#[specta::specta]
pub fn get_cli_install_status() -> Result<CliInstallStatus, String> {
    cap_cli_install::status()
}

#[tauri::command]
#[specta::specta]
pub fn install_cli() -> Result<CliInstallStatus, String> {
    cap_cli_install::install()
}

#[tauri::command]
#[specta::specta]
pub fn install_cli_shim() -> Result<CliInstallStatus, String> {
    cap_cli_install::install_shim()
}

#[tauri::command]
#[specta::specta]
pub fn add_cli_to_path() -> Result<CliInstallStatus, String> {
    cap_cli_install::add_to_path()
}

#[tauri::command]
#[specta::specta]
pub fn remove_cli_from_path() -> Result<CliInstallStatus, String> {
    cap_cli_install::remove_from_path()
}

#[tauri::command]
#[specta::specta]
pub fn migrate_legacy_cli() -> Result<CliInstallStatus, String> {
    cap_cli_install::migrate_legacy_shim()
}

#[tauri::command]
#[specta::specta]
pub fn uninstall_cli() -> Result<CliInstallStatus, String> {
    cap_cli_install::uninstall()
}
