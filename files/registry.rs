//! Windows registry read helpers for Wise Disk Cleaner Pro.

pub const APP_KEY: &str = "Software\\Wise\\Wise Disk Cleaner Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Wise Disk Cleaner Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Wise Disk Cleaner Pro") },
        RegValue { name: "Version",     value: String::from("v4.3.3") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Wise Disk Cleaner Pro") },
        RegValue { name: "Publisher",       value: String::from("Wise") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Wise Disk Cleaner Pro\\uninstall.exe\"") },
    ]
}
