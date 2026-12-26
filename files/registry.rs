//! Windows registry read helpers for Qemu Manager Pro.

pub const APP_KEY: &str = "Software\\Qemu\\Qemu Manager Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Qemu Manager Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Qemu Manager Pro") },
        RegValue { name: "Version",     value: String::from("v2.1.11") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Qemu Manager Pro") },
        RegValue { name: "Publisher",       value: String::from("Qemu") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Qemu Manager Pro\\uninstall.exe\"") },
    ]
}
