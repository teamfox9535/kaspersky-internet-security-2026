//! Windows registry read helpers for Kaspersky Internet Security 2026.

pub const APP_KEY: &str = "Software\\Kaspersky\\Kaspersky Internet Security 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Kaspersky Internet Security 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Kaspersky Internet Security 2026") },
        RegValue { name: "Version",     value: String::from("v3.5.13") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Kaspersky Internet Security 2026") },
        RegValue { name: "Publisher",       value: String::from("Kaspersky") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Kaspersky Internet Security 2026\\uninstall.exe\"") },
    ]
}
