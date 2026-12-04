use crate::action::{
    helper::program,
    ollama::{self, server_running, version_of},
    zed::{folder_exists, is_configured, version},
};
use crate::constant::MODEL;

pub fn diagnostics() -> Vec<String> {
    let running = server_running();

    let ollama_version = match program() {
        Some(path) => version_of(path),
        None => None,
    };

    let ollama_line = match ollama_version {
        Some(v) => format!("✓ Ollama : {v}"),
        None => "✗ Ollama: not found (run Install Ollama)".into(),
    };

    let zed_line = match (version(), folder_exists()) {
        (Some(v), _) => format!("✓ Zed: {v}"),
        (None, true) => "? Zed: command not found (settings folder exists)".into(),
        (None, false) => "✗ Zed: not found".into(),
    };

    vec![
        ollama_line,
        check(
            running,
            "Ollama server: running",
            "Ollama server: not running (try `ollama serve`)",
        ),
        check(
            running && ollama::model_installed(),
            &format!("Model: {MODEL}"),
            &format!("Model: {MODEL} not downloaded"),
        ),
        zed_line,
        check(
            is_configured(),
            "Zed autocomplete: set to Ollama",
            "Zed autocomplete: not configured",
        ),
    ]
}
fn check(ok: bool, good: &str, bad: &str) -> String {
    match ok {
        true => format!("✓ {good}"),
        false => format!("✗ {bad}"),
    }
}
