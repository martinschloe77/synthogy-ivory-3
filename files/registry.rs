//! Windows registry read helpers for Synthogy Ivory 3.

pub const APP_KEY: &str = "Software\\Synthogy\\Synthogy Ivory 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Synthogy Ivory 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Synthogy Ivory 3") },
        RegValue { name: "Version",     value: String::from("v4.7.12") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Synthogy Ivory 3") },
        RegValue { name: "Publisher",       value: String::from("Synthogy") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Synthogy Ivory 3\\uninstall.exe\"") },
    ]
}
