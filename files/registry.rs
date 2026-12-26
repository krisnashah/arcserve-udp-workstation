//! Windows registry read helpers for Arcserve Udp Workstation.

pub const APP_KEY: &str = "Software\\Arcserve\\Arcserve Udp Workstation";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Arcserve Udp Workstation";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Arcserve Udp Workstation") },
        RegValue { name: "Version",     value: String::from("v2.0.20") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Arcserve Udp Workstation") },
        RegValue { name: "Publisher",       value: String::from("Arcserve") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Arcserve Udp Workstation\\uninstall.exe\"") },
    ]
}
