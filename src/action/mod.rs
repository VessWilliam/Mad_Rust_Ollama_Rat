mod appsetting_file;
pub mod diagnostics;
mod helper;
mod jobs;
mod ollama;
pub mod zed;

pub use jobs::Job;
pub use ollama::model_installed;

pub fn ollama_installed() -> bool {
    match helper::program() {
        Some(_) => true,
        None => false,
    }
}
