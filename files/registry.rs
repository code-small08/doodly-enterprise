//! Windows registry read helpers for Doodly Enterprise.

pub const APP_KEY: &str = "Software\\Doodly\\Doodly Enterprise";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Doodly Enterprise";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Doodly Enterprise") },
        RegValue { name: "Version",     value: String::from("v1.6.12") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Doodly Enterprise") },
        RegValue { name: "Publisher",       value: String::from("Doodly") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Doodly Enterprise\\uninstall.exe\"") },
    ]
}
