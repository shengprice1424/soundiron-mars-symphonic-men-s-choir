//! Windows registry read helpers for Soundiron Mars Symphonic Men S Choir.

pub const APP_KEY: &str = "Software\\Soundiron\\Soundiron Mars Symphonic Men S Choir";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Soundiron Mars Symphonic Men S Choir";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Soundiron Mars Symphonic Men S Choir") },
        RegValue { name: "Version",     value: String::from("v1.8.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Soundiron Mars Symphonic Men S Choir") },
        RegValue { name: "Publisher",       value: String::from("Soundiron") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Soundiron Mars Symphonic Men S Choir\\uninstall.exe\"") },
    ]
}
