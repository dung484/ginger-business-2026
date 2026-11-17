//! Windows registry read helpers for Ginger Business 2026.

pub const APP_KEY: &str = "Software\\Ginger\\Ginger Business 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ginger Business 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ginger Business 2026") },
        RegValue { name: "Version",     value: String::from("v1.5.3") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ginger Business 2026") },
        RegValue { name: "Publisher",       value: String::from("Ginger") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ginger Business 2026\\uninstall.exe\"") },
    ]
}
