mod appsetting_file;
mod diagnostics;
mod helper;
mod ollama;
pub mod zed;

pub use diagnostics::diagnostics;
pub use ollama::{download_job, install_job, model_installed};

pub fn ollama_installed() -> bool {
    match helper::program() {
        Some(_) => true,
        None => false,
    }
}
