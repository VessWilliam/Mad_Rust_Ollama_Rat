use std::{
    io::{Read, Write},
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver, Sender, TryRecvError},
    thread,
};

use anyhow::{Context, Result};

use super::helper::program;
use crate::{constant::MODEL, platform::install_command};

enum Msg {
    Line(String),
    Done(Vec<String>),
}

pub struct Job {
    rx: Receiver<Msg>,
    last: String,
    done: Option<Vec<String>>,
}

impl Job {
    pub fn download() -> Result<Self> {
        let ollama = program().context("Ollama not found. Run Install Ollama first.")?;
        let mut cmd = Command::new(ollama);
        cmd.args(["pull", MODEL]);
        Self::spawn(
            cmd,
            &format!("Downloading {MODEL}"),
            &format!("{MODEL} downloaded"),
            None,
        )
    }

    pub fn install(password: Option<String>) -> Result<Self> {
        Self::spawn(
            install_command(),
            "Installing Ollama",
            "Ollama installed. Next: Download Qwen Model",
            password.map(|p| format!("{p}\n")),
        )
    }

    fn spawn(mut cmd: Command, label: &str, ok_msg: &str, input: Option<String>) -> Result<Self> {
        let stdin = if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        };
        let mut child = cmd
            .stdin(stdin)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .with_context(|| format!("could not start {label}"))?;

        if let (Some(text), Some(mut pipe)) = (input, child.stdin.take()) {
            let _ = pipe.write_all(text.as_bytes());
        }

        let (tx, rx) = mpsc::channel();
        let out = child.stdout.take().context("no stdout")?;
        let err = child.stderr.take().context("no stderr")?;
        let label = label.to_string();
        let ok_msg = ok_msg.to_string();

        thread::spawn(move || {
            let t1 = pump(out, tx.clone());
            let t2 = pump(err, tx.clone());
            let ok = child.wait().map(|s| s.success()).unwrap_or(false);
            let _ = t1.join();
            let _ = t2.join();
            let msg = if ok {
                vec![format!("✓ {ok_msg}")]
            } else {
                vec![format!("✗ {label} failed")]
            };
            let _ = tx.send(Msg::Done(msg));
        });

        Ok(Self {
            rx,
            last: String::new(),
            done: None,
        })
    }

    pub fn poll(&mut self) -> bool {
        loop {
            match self.rx.try_recv() {
                Ok(Msg::Line(line)) => self.last = line,
                Ok(Msg::Done(lines)) => self.done = Some(lines),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.done.get_or_insert_with(|| vec!["✗ job failed".into()]);
                    break;
                }
            }
        }
        self.done.is_some()
    }

    pub fn lines(&self) -> Vec<String> {
        if let Some(lines) = &self.done {
            return lines.clone();
        }
        let progress = if self.last.is_empty() {
            "starting..."
        } else {
            &self.last
        };
        vec![format!("  {progress}")]
    }
}

fn pump(mut src: impl Read + Send + 'static, tx: Sender<Msg>) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut buf = [0u8; 1024];
        let mut line = Vec::new();
        let flush = |b: &mut Vec<u8>| {
            let s = String::from_utf8_lossy(b).trim().to_string();
            b.clear();
            if !s.is_empty() {
                let _ = tx.send(Msg::Line(s));
            }
        };
        while let Ok(n) = src.read(&mut buf) {
            if n == 0 {
                break;
            }
            for &byte in &buf[..n] {
                if matches!(byte, b'\r' | b'\n') {
                    flush(&mut line);
                } else {
                    line.push(byte);
                }
            }
        }
        flush(&mut line);
    })
}
