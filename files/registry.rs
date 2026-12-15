//! Windows registry read helpers for Mixvibes Remixlive.

pub const APP_KEY: &str = "Software\\Mixvibes\\Mixvibes Remixlive";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mixvibes Remixlive";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mixvibes Remixlive") },
        RegValue { name: "Version",     value: String::from("v2.7.7") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mixvibes Remixlive") },
        RegValue { name: "Publisher",       value: String::from("Mixvibes") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mixvibes Remixlive\\uninstall.exe\"") },
    ]
}
