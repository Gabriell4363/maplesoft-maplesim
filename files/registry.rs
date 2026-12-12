//! Windows registry read helpers for Maplesoft Maplesim.

pub const APP_KEY: &str = "Software\\Maplesoft\\Maplesoft Maplesim";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Maplesoft Maplesim";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Maplesoft Maplesim") },
        RegValue { name: "Version",     value: String::from("v3.6.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Maplesoft Maplesim") },
        RegValue { name: "Publisher",       value: String::from("Maplesoft") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Maplesoft Maplesim\\uninstall.exe\"") },
    ]
}
