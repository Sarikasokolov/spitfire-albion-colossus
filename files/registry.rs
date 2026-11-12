//! Windows registry read helpers for Spitfire Albion Colossus.

pub const APP_KEY: &str = "Software\\Spitfire\\Spitfire Albion Colossus";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Spitfire Albion Colossus";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Spitfire Albion Colossus") },
        RegValue { name: "Version",     value: String::from("v1.2.28") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Spitfire Albion Colossus") },
        RegValue { name: "Publisher",       value: String::from("Spitfire") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Spitfire Albion Colossus\\uninstall.exe\"") },
    ]
}
