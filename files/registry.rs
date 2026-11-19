//! Windows registry read helpers for Red Giant Vfx Suite 5.

pub const APP_KEY: &str = "Software\\Red\\Red Giant Vfx Suite 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Red Giant Vfx Suite 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Red Giant Vfx Suite 5") },
        RegValue { name: "Version",     value: String::from("v3.7.4") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Red Giant Vfx Suite 5") },
        RegValue { name: "Publisher",       value: String::from("Red") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Red Giant Vfx Suite 5\\uninstall.exe\"") },
    ]
}
