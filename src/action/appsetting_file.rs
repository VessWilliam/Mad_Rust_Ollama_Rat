use anyhow::{Result, anyhow};
use jsonc_parser::cst::CstRootNode;
use jsonc_parser::{ParseOptions, json};
use std::fs::{self, create_dir_all, read_to_string};
use std::path::Path;

use crate::constant::{MODEL, OLLAMA_URL};

pub fn read_existing_text(file: &Path, existed: bool) -> Result<String> {
    let raw_text = match existed {
        true => read_to_string(file)?,
        false => String::new(),
    };

    match raw_text.trim().is_empty() {
        true => Ok("{}".to_string()),
        false => Ok(raw_text),
    }
}

pub fn set_edit_predictions(text: &str) -> Result<String> {
    let root = match CstRootNode::parse(text, &ParseOptions::default()) {
        Ok(parse) => parse,
        Err(e) => {
            return Err(anyhow!(
                "settings.json could not be parsed, left untouched ({e})"
            ));
        }
    };

    let obj = root.object_value_or_set();
    let value = json!({
        "provider": "ollama",
        "ollama": {
            "api_url": OLLAMA_URL,
            "model": MODEL,
            "prompt_format": "infer",
            "max_output_tokens": 512
        }
    });

    match obj.get("edit_predictions") {
        Some(prop) => prop.set_value(value),
        None => {
            obj.append("edit_predictions", value);
        }
    }

    Ok(root.to_string())
}

pub fn save_settings(dir: &Path, file: &Path, content: &str, existed: bool) -> Result<()> {
    create_dir_all(dir)?;

    match existed {
        true => {
            fs::copy(file, dir.join("settings.json.devbox.bak"))?;
        }
        false => {}
    }
    fs::write(file, content)?;
    Ok(())
}

pub fn format_result_line(file: &Path, existed: bool) -> Vec<String> {
    let mut lines = vec![
        " Zed autocomplete now uses Ollama".to_string(),
        format!("  model:  {MODEL}"),
        format!("  file:   {}", file.display()),
    ];

    match existed {
        true => lines.push("  backup: settings.json.devbox.bak (same folder)".into()),
        false => {}
    }

    lines
}
