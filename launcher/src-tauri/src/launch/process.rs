//! Starts the game and forwards its output until it exits.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::process::Stdio;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWriteExt, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;

use super::log_parser::{LogLine, Parser};
use super::Prepared;
use crate::error::AppError;

/// Log lines are sent to the UI in batches, so a chatty game can't flood it.
const BATCH_INTERVAL: Duration = Duration::from_millis(100);
#[cfg(windows)]
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct Extras<'a> {
    pub wrapper: Option<&'a str>,
    pub env: &'a BTreeMap<String, String>,
    /// Hidden from the log. Old versions print the session token.
    pub secret: &'a str,
    /// Written to standard input, which is then closed.
    pub stdin: Option<&'a str>,
    /// End the program when the future is dropped. Never set for a game.
    pub kill_on_drop: bool,
}

/// Runs until the game exits or `stop` fires. Returns the exit code.
pub async fn run(
    prepared: Prepared,
    extras: Extras<'_>,
    stop: &mut tokio::sync::oneshot::Receiver<()>,
    on_lines: impl Fn(Vec<LogLine>),
) -> Result<i32, AppError> {
    let wrapper = extras.wrapper.unwrap_or_default().split_whitespace();
    let mut parts = wrapper.map(str::to_string).chain(prepared.command);
    let program = parts
        .next()
        .ok_or_else(|| AppError::Invalid("The start command is empty.".into()))?;

    let mut command = Command::new(&program);
    command
        .args(parts)
        .envs(extras.env)
        .current_dir(&prepared.game_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(extras.kill_on_drop);
    if extras.stdin.is_some() {
        command.stdin(Stdio::piped());
    }
    #[cfg(windows)]
    command.creation_flags(CREATE_NO_WINDOW);
    let mut child = command
        .spawn()
        .map_err(|error| AppError::Invalid(format!("Could not start {program}: {error}")))?;

    if let (Some(text), Some(mut input)) = (extras.stdin, child.stdin.take()) {
        // A program that quit already reports why on its own.
        let _ = input.write_all(text.as_bytes()).await;
    }

    let (sender, mut receiver) = mpsc::unbounded_channel();
    if let Some(stdout) = child.stdout.take() {
        tokio::spawn(forward(stdout, sender.clone()));
    }
    if let Some(stderr) = child.stderr.take() {
        tokio::spawn(forward(stderr, sender));
    }

    let log_dir = prepared.game_dir.join("logs");
    fs::create_dir_all(&log_dir)?;
    let mut log_file = fs::File::create(log_dir.join("launcher-latest.log"))?;

    let mut batch = Vec::new();
    let mut ticker = tokio::time::interval(BATCH_INTERVAL);
    let mut stopped = false;
    loop {
        tokio::select! {
            line = receiver.recv() => {
                // Both streams are closed, so the game has ended.
                let Some(mut line): Option<LogLine> = line else { break };
                if extras.secret.len() > 1 {
                    line.text = line.text.replace(extras.secret, "***");
                }
                writeln!(log_file, "[{}] [{}/{}] {}", line.time, line.thread, line.level, line.text)?;
                batch.push(line);
            }
            _ = ticker.tick() => {
                if !batch.is_empty() {
                    on_lines(std::mem::take(&mut batch));
                }
            }
            result = &mut *stop, if !stopped => {
                stopped = true;
                if result.is_ok() {
                    child.kill().await?;
                }
            }
        }
    }
    if !batch.is_empty() {
        on_lines(batch);
    }
    let status = child.wait().await?;
    Ok(if stopped {
        0
    } else {
        status.code().unwrap_or(-1)
    })
}

/// Reads one output stream. Bytes that are not UTF-8 are replaced, not treated as an error.
async fn forward(stream: impl AsyncRead + Unpin, sender: mpsc::UnboundedSender<LogLine>) {
    let mut reader = BufReader::new(stream);
    let mut parser = Parser::default();
    let mut bytes = Vec::new();
    while reader
        .read_until(b'\n', &mut bytes)
        .await
        .is_ok_and(|read| read > 0)
    {
        let text = String::from_utf8_lossy(&bytes);
        if let Some(line) = parser.push(text.trim_end_matches(['\r', '\n'])) {
            if sender.send(line).is_err() {
                break;
            }
        }
        bytes.clear();
    }
}
