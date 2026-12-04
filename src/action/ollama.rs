use std::{
    ffi::OsStr,
    net::{TcpStream, ToSocketAddrs},
    process::Command,
    time::Duration,
};

use super::helper::program;
use crate::constant::{MODEL, OLLAMA_ADDR};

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
