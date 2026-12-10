use super::helper::program;
use crate::{
    constant::{MODEL, OLLAMA_ADDR},
    jobs::Job,
    platform::install_command,
};
use anyhow::{Context, Result};
use std::{
    ffi::OsStr,
    net::{TcpStream, ToSocketAddrs},
    process::Command,
    time::Duration,
};

pub fn model_installed() -> bool {
    let ollama = match program() {
        Some(path) => path,
        None => return false,
    };

    match Command::new(ollama).arg("list").output() {
        Ok(output) => String::from_utf8_lossy(&output.stdout).contains(MODEL),
        Err(_) => false,
    }
}

pub fn server_running() -> bool {
    let addrs = match OLLAMA_ADDR.to_socket_addrs() {
        Ok(addrs) => addrs,
        Err(_) => return false,
    };

    for addr in addrs {
        match TcpStream::connect_timeout(&addr, Duration::from_millis(500)) {
            Ok(_) => return true,
            Err(_) => {}
        }
    }
    false
}

pub fn version_of(program: impl AsRef<OsStr>) -> Option<String> {
    let out = match Command::new(program).arg("--version").output() {
        Ok(output) => output,
        Err(_) => return None,
    };

    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );

    let mut fallback: Option<String> = None;

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        let cleaned = match line.strip_prefix("Warning: ") {
            Some(rest) => rest.to_string(),
            None => line.to_string(),
        };

        if line.to_lowercase().contains("version") {
            return Some(cleaned);
        }

        match fallback {
            Some(_) => {}
            None => fallback = Some(cleaned),
        }
    }

    fallback
}

pub fn install_job(pass: Option<String>) -> Result<Job> {
    Job::start(
        install_command(),
        "Installing olllama",
        "Ollama installed. Next: Download Qwen Model",
        pass.map(|p| format!("{p}\n")),
    )
}

pub fn download_job() -> Result<Job> {
    let ollama = program().context("Ollama not found. Run Install Ollama first.")?;
    let mut cmd = Command::new(ollama);
    cmd.args(["pull", MODEL]);

    Job::start(
        cmd,
        &format!("Downloading {MODEL}"),
        &format!("{MODEL} downloaded"),
        None,
    )
}
