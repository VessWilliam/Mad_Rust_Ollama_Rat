use std::{path::PathBuf, process::Command};

const INSTALL_SCRIPT: &str = "curl -fsSL https://ollama.com/install.sh | sh";

fn is_root() -> bool {
    match Command::new("id").arg("-u").output() {
        Ok(out) => String::from_utf8_lossy(&out.stdout).trim() == "0",
        Err(_) => false,
    }
}

pub fn needs_password() -> bool {
    match is_root() {
        true => false,
        false => match Command::new("sudo").args(["-n", "true"]).output() {
            Ok(out) => !out.status.success(),
            Err(_) => true,
        },
    }
}

pub fn install_command() -> Command {
    match is_root() {
        true => {
            let mut c = Command::new("sh");
            c.args(["-c", INSTALL_SCRIPT]);
            c
        }
        false => {
            let mut c = Command::new("sudo");
            c.args(["-S", "-p", "", "sh", "-c", INSTALL_SCRIPT]);
            c
        }
    }
}

pub fn ollama_fallback() -> Option<PathBuf> {
    None
}

pub fn zed_config_dir() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("zed"))
}

pub const ZED_COMMANDS: &[&str] = &["zed", "zeditor"];

pub fn zed_fallback() -> Option<PathBuf> {
    None
}
