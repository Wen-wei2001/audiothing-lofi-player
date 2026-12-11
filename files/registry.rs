//! Windows registry read helpers for Audiothing Lofi Player.

pub const APP_KEY: &str = "Software\\Audiothing\\Audiothing Lofi Player";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Audiothing Lofi Player";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Audiothing Lofi Player") },
        RegValue { name: "Version",     value: String::from("v4.1.9") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Audiothing Lofi Player") },
        RegValue { name: "Publisher",       value: String::from("Audiothing") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Audiothing Lofi Player\\uninstall.exe\"") },
    ]
}
