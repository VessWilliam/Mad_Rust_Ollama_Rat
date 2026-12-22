use std::{
    io::{BufRead, BufReader, Read, Write},
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver, Sender, TryRecvError},
    thread::{self, JoinHandle, spawn},
};

use anyhow::{Context, Result};

enum Msg {
    Line(String),
    Done(Result<String, String>),
}

pub struct Job {
    rx: Receiver<Msg>,
    last: String,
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
                let _ = pipe.write_all(text.as_bytes());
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
                _ => Err(format!("{label} failed")),
            };
            let _ = tx.send(Msg::Done(result));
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
                Ok(Msg::Done(Ok(msg))) => self.done = Some(vec![format!("✓ {msg}")]),
                Ok(Msg::Done(Err(msg))) => {
                    let mut lines = vec![format!("✗ {msg}")];
                    if !self.last.is_empty() {
                        lines.push(format!("  {}", self.last));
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

    pub fn lines(&self) -> Vec<String> {
        match &self.done {
            Some(l) => l.clone(),
            None if self.last.is_empty() => vec![" starting...".into()],
            None => vec![format!(" {}", self.last)],
        }
    }
}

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

fn spawn_pump<R: Read + Send + 'static>(src: R, tx: Sender<Msg>) -> JoinHandle<()> {
    thread::spawn(move || {
        let mut reader = BufReader::new(src);
        let mut buf = Vec::new();

        loop {
            buf.clear();
            let bytes = match reader.read_until(b'\n', &mut buf) {
                Ok(n) if n > 0 => n,
                _ => break,
            };

            for part in buf[..bytes].split(|&b| b == b'\r') {
                let cleaned = strip_ansi(&String::from_utf8_lossy(part));
                match cleaned.trim() {
                    "" => {}
                    line => {
                        let _ = tx.send(Msg::Line(line.to_string()));
                    }
                }
            }
        }
    })
}

fn join_pump(handle: Option<JoinHandle<()>>) {
    match handle {
        Some(h) => {
            let _ = h.join();
        }
        None => {}
    }
}
