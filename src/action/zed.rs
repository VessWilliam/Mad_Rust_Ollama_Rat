use crate::action::appsetting_file::format_result_line;
use crate::action::appsetting_file::read_existing_text;
use crate::action::appsetting_file::save_settings;
use crate::action::appsetting_file::set_edit_predictions;
use crate::action::{helper::report, ollama::version_of};
use crate::platform::zed_fallback;
use crate::platform::{ZED_COMMANDS, zed_config_dir};
use anyhow::{Context, Result};
use std::fs::{self};

pub fn configure_zed() -> Vec<String> {
    report(try_configure())
}

fn try_configure() -> Result<Vec<String>> {
    let dir = zed_config_dir().context("could not find your config folder")?;
    let file = dir.join("settings.json");
    let existed = file.exists();

    let initial_text = read_existing_text(&file, existed)?;
    let update_text = set_edit_predictions(&initial_text)?;

    save_settings(&dir, &file, &update_text, existed)?;

    Ok(format_result_line(&file, existed))
}

// ---------- Checks used by Diagnostic ----------

pub fn version() -> Option<String> {
    let cli_version = match zed_fallback() {
        Some(cli) => version_of(&cli),
        None => None,
    };

    match cli_version {
        Some(v) => return Some(v),
        None => {}
    }

    for cmd in ZED_COMMANDS {
        match version_of(cmd) {
            Some(v) => {
                let clean = v.split('-').next().unwrap_or(&v).trim().to_string();
                return Some(clean);
            }
            None => {}
        }
    }
    None
}

pub fn folder_exists() -> bool {
    match zed_config_dir() {
        Some(dir) => dir.is_dir(),
        None => false,
    }
}

pub fn is_configured() -> bool {
    let dir = match zed_config_dir() {
        Some(d) => d,
        None => return false,
    };

    let content = match fs::read_to_string(dir.join("settings.json")) {
        Ok(text) => text,
        Err(_) => return false,
    };

    match content.contains("edit_predictions") && content.contains("\"ollama\"") {
        true => true,
        false => false,
    }
}
