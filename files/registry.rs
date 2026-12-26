//! Windows registry read helpers for Multi Commander Pro.

pub const APP_KEY: &str = "Software\\Multi\\Multi Commander Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Multi Commander Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Multi Commander Pro") },
        RegValue { name: "Version",     value: String::from("v3.6.17") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Multi Commander Pro") },
        RegValue { name: "Publisher",       value: String::from("Multi") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Multi Commander Pro\\uninstall.exe\"") },
    ]
}
