//! Windows registry read helpers for Waves Infected Mushroom Pusher.

pub const APP_KEY: &str = "Software\\Waves\\Waves Infected Mushroom Pusher";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Waves Infected Mushroom Pusher";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Waves Infected Mushroom Pusher") },
        RegValue { name: "Version",     value: String::from("v1.3.25") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Waves Infected Mushroom Pusher") },
        RegValue { name: "Publisher",       value: String::from("Waves") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Waves Infected Mushroom Pusher\\uninstall.exe\"") },
    ]
}
