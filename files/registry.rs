//! Windows registry read helpers for Xfer Lfotool.

pub const APP_KEY: &str = "Software\\Xfer\\Xfer Lfotool";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Xfer Lfotool";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Xfer Lfotool") },
        RegValue { name: "Version",     value: String::from("v4.0.17") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Xfer Lfotool") },
        RegValue { name: "Publisher",       value: String::from("Xfer") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Xfer Lfotool\\uninstall.exe\"") },
    ]
}
