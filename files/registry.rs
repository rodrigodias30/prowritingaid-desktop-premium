//! Windows registry read helpers for Prowritingaid Desktop Premium.

pub const APP_KEY: &str = "Software\\Prowritingaid\\Prowritingaid Desktop Premium";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Prowritingaid Desktop Premium";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Prowritingaid Desktop Premium") },
        RegValue { name: "Version",     value: String::from("v2.2.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Prowritingaid Desktop Premium") },
        RegValue { name: "Publisher",       value: String::from("Prowritingaid") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Prowritingaid Desktop Premium\\uninstall.exe\"") },
    ]
}
