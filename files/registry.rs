//! Windows registry read helpers for Epic Games Unreal Engine 5 5.

pub const APP_KEY: &str = "Software\\Epic\\Epic Games Unreal Engine 5 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Epic Games Unreal Engine 5 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Epic Games Unreal Engine 5 5") },
        RegValue { name: "Version",     value: String::from("v2.1.27") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Epic Games Unreal Engine 5 5") },
        RegValue { name: "Publisher",       value: String::from("Epic") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Epic Games Unreal Engine 5 5\\uninstall.exe\"") },
    ]
}
