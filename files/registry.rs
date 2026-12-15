//! Windows registry read helpers for Autodesk Flare 2026.

pub const APP_KEY: &str = "Software\\Autodesk\\Autodesk Flare 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Autodesk Flare 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Autodesk Flare 2026") },
        RegValue { name: "Version",     value: String::from("v1.2.23") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Autodesk Flare 2026") },
        RegValue { name: "Publisher",       value: String::from("Autodesk") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Autodesk Flare 2026\\uninstall.exe\"") },
    ]
}
