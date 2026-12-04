use std::{path::PathBuf, process::Command};

use dirs::{config_dir, data_local_dir};

pub fn needs_password() -> bool {
    false
}

pub fn install_command() -> Command {
    let mut c = Command::new("powershell");
    c.args([
        "-NoProfile",
        "-ExecutionPolicy",
        "Bypass",
        "-Command",
        "$ProgressPreference = 'SilentlyContinue'; $ErrorActionPreference = 'Stop'; irm https://ollama.com/install.ps1 | iex",
    ]);
    c
}

pub fn ollama_fallback() -> Option<PathBuf> {
    let path = data_local_dir()?
        .join("Programs")
        .join("Ollama")
        .join("Ollama.exe");
    path.exists().then_some(path)
}

pub fn zed_config_dir() -> Option<PathBuf> {
    config_dir().map(|m| m.join("Zed"))
}

pub const ZED_COMMANDS: &[&str] = &["zed"];

pub fn zed_fallback() -> Option<PathBuf> {
    let path = data_local_dir()?
        .join("Programs")
        .join("Zed")
        .join("bin")
        .join("Zed.exe");
    path.exists().then_some(path)
}
