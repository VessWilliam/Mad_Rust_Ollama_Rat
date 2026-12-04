use crate::platform::ollama_fallback;
use anyhow::Result;
use std::{path::PathBuf, process::Command};

pub fn program() -> Option<PathBuf> {
    match Command::new("ollama").arg("--version").output().is_ok() {
        true => return Some(PathBuf::from("ollama")),
        false => (),
    }
    ollama_fallback()
}
pub fn report(result: Result<Vec<String>>) -> Vec<String> {
    match result {
        Ok(items) => items,
        Err(err) => vec![format!("✗ {err:#}")],
    }
}
