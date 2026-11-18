//! Windows registry read helpers for Terragen 4 Pro.

pub const APP_KEY: &str = "Software\\Terragen\\Terragen 4 Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Terragen 4 Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Terragen 4 Pro") },
        RegValue { name: "Version",     value: String::from("v1.5.26") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Terragen 4 Pro") },
        RegValue { name: "Publisher",       value: String::from("Terragen") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Terragen 4 Pro\\uninstall.exe\"") },
    ]
}
