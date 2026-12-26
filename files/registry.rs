//! Windows registry read helpers for Tugzip Portable.

pub const APP_KEY: &str = "Software\\Tugzip\\Tugzip Portable";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tugzip Portable";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tugzip Portable") },
        RegValue { name: "Version",     value: String::from("v1.4.18") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tugzip Portable") },
        RegValue { name: "Publisher",       value: String::from("Tugzip") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tugzip Portable\\uninstall.exe\"") },
    ]
}
