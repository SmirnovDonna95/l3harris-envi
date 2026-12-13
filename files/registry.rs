//! Windows registry read helpers for L3Harris Envi.

pub const APP_KEY: &str = "Software\\L3Harris\\L3Harris Envi";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\L3Harris Envi";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\L3Harris Envi") },
        RegValue { name: "Version",     value: String::from("v3.3.21") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("L3Harris Envi") },
        RegValue { name: "Publisher",       value: String::from("L3Harris") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\L3Harris Envi\\uninstall.exe\"") },
    ]
}
