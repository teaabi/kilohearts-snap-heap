//! Windows registry read helpers for Kilohearts Snap Heap.

pub const APP_KEY: &str = "Software\\Kilohearts\\Kilohearts Snap Heap";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Kilohearts Snap Heap";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Kilohearts Snap Heap") },
        RegValue { name: "Version",     value: String::from("v1.9.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Kilohearts Snap Heap") },
        RegValue { name: "Publisher",       value: String::from("Kilohearts") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Kilohearts Snap Heap\\uninstall.exe\"") },
    ]
}
