//! Windows registry read helpers for Waves F6 Rta.

pub const APP_KEY: &str = "Software\\Waves\\Waves F6 Rta";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Waves F6 Rta";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Waves F6 Rta") },
        RegValue { name: "Version",     value: String::from("v4.0.26") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Waves F6 Rta") },
        RegValue { name: "Publisher",       value: String::from("Waves") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Waves F6 Rta\\uninstall.exe\"") },
    ]
}
