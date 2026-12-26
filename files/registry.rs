//! Windows registry read helpers for Adobe Aero Mobile.

pub const APP_KEY: &str = "Software\\Adobe\\Adobe Aero Mobile";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Adobe Aero Mobile";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Adobe Aero Mobile") },
        RegValue { name: "Version",     value: String::from("v2.8.10") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Adobe Aero Mobile") },
        RegValue { name: "Publisher",       value: String::from("Adobe") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Adobe Aero Mobile\\uninstall.exe\"") },
    ]
}
