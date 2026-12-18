//! Server addresses as players type them: `host`, `host:port`, `[ipv6]:port`.

use crate::error::AppError;

const DEFAULT_PORT: u16 = 25565;
/// The longest host name DNS allows.
const MAX_HOST_LENGTH: usize = 253;

#[derive(Debug, PartialEq)]
pub struct Address {
    pub host: String,
    pub port: u16,
}

/// Also refuses anything the game could mistake for a start option (`-…`).
pub fn parse(address: &str) -> Result<Address, AppError> {
    let invalid = || {
        AppError::Invalid(format!(
            "\"{address}\" is not a server address. Use something like play.example.com:25565."
        ))
    };
    let (host, port) = if let Some(rest) = address.strip_prefix('[') {
        let (host, after) = rest.split_once(']').ok_or_else(invalid)?;
        match after.strip_prefix(':') {
            Some(port) => (host, Some(port)),
            None if after.is_empty() => (host, None),
            None => return Err(invalid()),
        }
    } else {
        match address.split_once(':') {
            // More than one colon is a bare IPv6 address.
            Some((host, port)) if !port.contains(':') => (host, Some(port)),
            _ => (address, None),
        }
    };
    let port = match port {
        Some(port) => port.parse().map_err(|_| invalid())?,
        None => DEFAULT_PORT,
    };
    let odd = |c: char| c.is_whitespace() || c.is_control() || c == '/';
    if host.is_empty()
        || host.len() > MAX_HOST_LENGTH
        || address.starts_with('-')
        || host.starts_with('-')
        || address.contains(odd)
    {
        return Err(invalid());
    }
    Ok(Address {
        host: host.to_string(),
        port,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hosts_and_ports_are_split() {
        let check = |text: &str| parse(text).map(|a| (a.host, a.port)).ok();
        assert_eq!(check("example.com"), Some(("example.com".into(), 25565)));
        assert_eq!(check("10.0.0.1:25570"), Some(("10.0.0.1".into(), 25570)));
        assert_eq!(check("[::1]:25566"), Some(("::1".into(), 25566)));
        assert_eq!(check("fe80::1"), Some(("fe80::1".into(), 25565)));
        for bad in [
            "",
            "a b",
            "host:x",
            "host:99999",
            "--demo",
            ":25565",
            "[::1",
        ] {
            assert_eq!(check(bad), None, "{bad}");
        }
    }
}
