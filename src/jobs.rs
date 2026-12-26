use std::{
    io::{ErrorKind::Interrupted, Read, Write},
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver, Sender, TryRecvError},
    thread::{self, JoinHandle, spawn},
};

use anyhow::{Context, Result};

const BAR_WIDTH: usize = 20;

enum Msg {
    Line(String),
    Done(Result<String, String>),
}

pub struct Job {
    rx: Receiver<Msg>,
    last: String,
    progress: Option<f32>,
    done: Option<Vec<String>>,
}

impl Job {
    pub fn start(
        mut cmd: Command,
        label: &str,
        ok_msg: &str,
        input: Option<String>,
    ) -> Result<Self> {
        let stdin = match input {
            Some(_) => Stdio::piped(),
            None => Stdio::null(),
        };

        let mut child = cmd
            .stdin(stdin)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .with_context(|| format!("could not start {label}"))?;

        match (input, child.stdin.take()) {
            (Some(text), Some(mut pipe)) => {
                pipe.write_all(text.as_bytes())?;
            }
            _ => {}
        }

        let (tx, rx) = mpsc::channel();

        let out = child.stdout.take().map(|r| spawn_pump(r, tx.clone()));
        let err = child.stderr.take().map(|r| spawn_pump(r, tx.clone()));

        let label = label.to_string();
        let ok_msg = ok_msg.to_string();

        spawn(move || {
            let status = child.wait();

            join_pump(out);
            join_pump(err);

            let result = match status {
                Ok(s) if s.success() => Ok(ok_msg),
                Ok(s) => Err(format!("{label} failed (exit code: {:?})", s.code())),
                Err(e) => Err(format!("{label} failed: {e}")),
            };

            let _ = tx.send(Msg::Done(result));
        });

        Ok(Self {
            rx,
            last: String::new(),
            progress: None,
            done: None,
        })
    }

    // ---------- Poll Background Job ----------

    pub fn poll(&mut self) -> bool {
        loop {
            match self.rx.try_recv() {
                Ok(Msg::Line(line)) => {
                    self.progress = match parse_percent(&line) {
                        Some(percent) => Some(percent),
                        None => self.progress,
                    };

                    self.last = line;
                }

                Ok(Msg::Done(Ok(msg))) => {
                    self.progress = Some(100.0);
                    self.done = Some(vec![format!("✓ {msg}")]);
                }

                Ok(Msg::Done(Err(msg))) => {
                    let mut lines = vec![format!("✗ {msg}")];

                    match self.last.is_empty() {
                        true => {}
                        false => lines.push(format!("  {}", self.last)),
                    }

                    self.done = Some(lines);
                }

                Err(TryRecvError::Empty) => break,

                Err(TryRecvError::Disconnected) => {
                    self.done.get_or_insert_with(|| vec!["✗ job failed".into()]);
                    break;
                }
            }
        }

        self.done.is_some()
    }

    // ---------- Display Output ----------

    pub fn lines(&self) -> Vec<String> {
        match &self.done {
            Some(lines) => lines.clone(),

            None => match self.progress {
                Some(percent) => {
                    vec![format_progress(percent)]
                }

                None => match self.last.is_empty() {
                    true => vec!["Starting...".into()],
                    false => vec![format!(" {}", self.last)],
                },
            },
        }
    }
}

// ---------- Parse Percentage ----------

fn parse_percent(line: &str) -> Option<f32> {
    for part in line.split_whitespace() {
        let value = match part.strip_suffix('%') {
            Some(value) => value,
            None => continue,
        };

        let percent = match value.parse::<f32>() {
            Ok(percent) => percent,
            Err(_) => continue,
        };

        match (percent.is_finite(), (0.0..=100.0).contains(&percent)) {
            (true, true) => return Some(percent),
            _ => {}
        }
    }

    None
}

// ---------- Format Progress Bar ----------

fn format_progress(percent: f32) -> String {
    let filled = ((percent / 100.0) * BAR_WIDTH as f32).round() as usize;

    let filled = filled.min(BAR_WIDTH);
    let empty = BAR_WIDTH - filled;

    let bar = format!("{}{}", "█".repeat(filled), "░".repeat(empty),);

    format!("[{bar}] {percent:.1}%")
}

// ---------- Remove ANSI Codes ----------

pub fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            '\u{1b}' if chars.next_if_eq(&'[').is_some() => {
                chars.find(|n| ('@'..='~').contains(n));
            }

            _ => out.push(c),
        }
    }

    out
}

// ---------- Capture Process Output ----------

fn spawn_pump<R: Read + Send + 'static>(mut src: R, tx: Sender<Msg>) -> JoinHandle<()> {
    thread::spawn(move || {
        let mut chunk = [0u8; 1024];
        let mut buf = Vec::new();

        loop {
            let size = match src.read(&mut chunk) {
                Ok(0) => break,
                Ok(size) => size,
                Err(e) if e.kind() == Interrupted => continue,
                Err(_) => break,
            };

            for &byte in &chunk[..size] {
                match byte {
                    b'\n' | b'\r' => send_line(&mut buf, &tx),
                    _ => buf.push(byte),
                }
            }
        }

        send_line(&mut buf, &tx);
    })
}

fn send_line(buf: &mut Vec<u8>, tx: &Sender<Msg>) {
    if buf.is_empty() {
        return;
    }

    let cleaned = strip_ansi(&String::from_utf8_lossy(buf));

    match cleaned.trim().is_empty() {
        true => {}
        false => {
            let _ = tx.send(Msg::Line(cleaned.trim().to_string()));
        }
    }

    buf.clear();
}

// ---------- Join Threads ----------

fn join_pump(handle: Option<JoinHandle<()>>) {
    match handle {
        Some(h) => {
            let _ = h.join();
        }

        None => {}
    }
}
