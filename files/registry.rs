//! Windows registry read helpers for Sophos Intercept X Advanced.

pub const APP_KEY: &str = "Software\\Sophos\\Sophos Intercept X Advanced";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sophos Intercept X Advanced";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sophos Intercept X Advanced") },
        RegValue { name: "Version",     value: String::from("v1.4.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sophos Intercept X Advanced") },
        RegValue { name: "Publisher",       value: String::from("Sophos") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sophos Intercept X Advanced\\uninstall.exe\"") },
    ]
}
