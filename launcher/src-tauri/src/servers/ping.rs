//! Server List Ping: asks a server for its MOTD, player count, icon and latency.
//! <https://minecraft.wiki/w/Java_Edition_protocol/Server_List_Ping>

use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use super::Address;
use crate::error::AppError;

const TIMEOUT: Duration = Duration::from_secs(3);
/// The answer carries the icon, so it is large, but never this large.
const MAX_PACKET: usize = 1 << 20;
const ICON_PREFIX: &str = "data:image/png;base64,";

#[derive(Debug, PartialEq, Serialize)]
pub struct Status {
    pub motd: String,
    pub online: u64,
    pub max: u64,
    pub latency_ms: u64,
    /// `data:` URL of the server's icon.
    pub icon: Option<String>,
}

fn unreachable_server() -> AppError {
    AppError::Invalid("The server did not answer. Check the address or try again later.".into())
}

fn push_varint(buffer: &mut Vec<u8>, mut value: u32) {
    while value >= 0x80 {
        buffer.push(value as u8 | 0x80);
        value >>= 7;
    }
    buffer.push(value as u8);
}

/// Length-prefixed packet with the given id and body.
fn packet(id: u8, body: &[u8]) -> Vec<u8> {
    let mut result = Vec::new();
    push_varint(&mut result, body.len() as u32 + 1);
    result.push(id);
    result.extend_from_slice(body);
    result
}

/// The handshake that asks for the status, followed by the status request itself.
fn request(address: &Address) -> Vec<u8> {
    let mut body = Vec::new();
    // Protocol version -1: we only want to look.
    push_varint(&mut body, u32::MAX);
    push_varint(&mut body, address.host.len() as u32);
    body.extend_from_slice(address.host.as_bytes());
    body.extend_from_slice(&address.port.to_be_bytes());
    push_varint(&mut body, 1);
    let mut result = packet(0, &body);
    result.extend(packet(0, &[]));
    result
}

async fn read_varint(stream: &mut (impl AsyncReadExt + Unpin)) -> Result<usize, AppError> {
    let mut value = 0usize;
    for shift in (0..35).step_by(7) {
        let byte = stream.read_u8().await?;
        value |= usize::from(byte & 0x7f) << shift;
        if byte < 0x80 {
            return Ok(value);
        }
    }
    Err(unreachable_server())
}

/// A chat component is a string, a list, or an object with `text` and `extra` parts.
fn plain_text(component: &Value) -> String {
    match component {
        Value::String(text) => text.clone(),
        Value::Array(parts) => parts.iter().map(plain_text).collect(),
        Value::Object(object) => {
            let mut text = object.get("text").map(plain_text).unwrap_or_default();
            text.extend(object.get("extra").map(plain_text));
            text
        }
        _ => String::new(),
    }
}

/// Removes the `§x` colour codes.
fn without_codes(text: &str) -> String {
    let mut parts = text.split('§');
    let mut result = parts.next().unwrap_or_default().to_string();
    result.extend(parts.map(|part| part.chars().skip(1).collect::<String>()));
    result.trim().to_string()
}

fn status(json: &[u8], latency_ms: u64) -> Result<Status, AppError> {
    let answer: Value = serde_json::from_slice(json).map_err(|_| unreachable_server())?;
    let icon = answer["favicon"]
        .as_str()
        .filter(|icon| icon.starts_with(ICON_PREFIX))
        .map(str::to_string);
    Ok(Status {
        motd: without_codes(&plain_text(&answer["description"])),
        online: answer["players"]["online"].as_u64().unwrap_or(0),
        max: answer["players"]["max"].as_u64().unwrap_or(0),
        latency_ms,
        icon,
    })
}

async fn exchange(address: &Address) -> Result<Status, AppError> {
    let mut stream = TcpStream::connect((address.host.as_str(), address.port)).await?;
    let started = Instant::now();
    stream.write_all(&request(address)).await?;
    let length = read_varint(&mut stream).await?;
    let latency_ms = started.elapsed().as_millis() as u64;
    if length > MAX_PACKET || read_varint(&mut stream).await? != 0 {
        return Err(unreachable_server());
    }
    let text_length = read_varint(&mut stream).await?;
    if text_length > length {
        return Err(unreachable_server());
    }
    let mut json = vec![0; text_length];
    stream.read_exact(&mut json).await?;
    status(&json, latency_ms)
}

/// shortcut: no DNS SRV lookup, so a domain that only works through an SRV record shows as
/// unreachable here (the game itself still joins it). Add a DNS resolver if users hit this.
pub async fn ping(address: &Address) -> Result<Status, AppError> {
    tokio::time::timeout(TIMEOUT, exchange(address))
        .await
        .map_err(|_| unreachable_server())?
        .map_err(|_| unreachable_server())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_server_answer_is_read() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut asked = [0; 64];
            let _ = stream.read(&mut asked).await.unwrap();
            let json = r#"{"description":{"text":"§aHi ","extra":[{"text":"§lthere"}]},
                "players":{"online":2,"max":20},"favicon":"javascript:x"}"#;
            let mut body = Vec::new();
            push_varint(&mut body, json.len() as u32);
            body.extend_from_slice(json.as_bytes());
            stream.write_all(&packet(0, &body)).await.unwrap();
        });
        let address = Address {
            host: "127.0.0.1".into(),
            port,
        };
        let status = ping(&address).await.unwrap();
        server.await.unwrap();
        assert_eq!(status.motd, "Hi there");
        assert_eq!((status.online, status.max, status.icon), (2, 20, None));
    }
}
