//! Windows registry read helpers for Uad Manley Massive Passive.

pub const APP_KEY: &str = "Software\\Uad\\Uad Manley Massive Passive";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Uad Manley Massive Passive";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Uad Manley Massive Passive") },
        RegValue { name: "Version",     value: String::from("v2.2.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Uad Manley Massive Passive") },
        RegValue { name: "Publisher",       value: String::from("Uad") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Uad Manley Massive Passive\\uninstall.exe\"") },
    ]
}
