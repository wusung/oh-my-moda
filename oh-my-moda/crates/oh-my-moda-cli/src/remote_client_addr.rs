//! REQ-208 FR-208-01: parse the `--remote-control-client <ADDR>` value.
//!
//! Accepted forms (`host[:port]`, default port [`DEFAULT_REMOTE_PORT`]):
//! `host`, `host:port`, `1.2.3.4`, `[::1]`, `[::1]:port`, bare `::1`.

/// Default remote-control port (same as the `--remote-control` server bind).
pub const DEFAULT_REMOTE_PORT: u16 = 15001;

/// Normalize `addr` into a connectable `host:port` string.
///
/// Errors describe what is wrong so the CLI can print them verbatim (FR-208-05).
pub fn normalize_remote_addr(addr: &str) -> Result<String, String> {
    let addr = addr.trim();
    if addr.is_empty() {
        return Err("address must not be empty (expected host[:port])".to_string());
    }
    if let Some(rest) = addr.strip_prefix('[') {
        let (host, tail) = rest
            .split_once(']')
            .ok_or_else(|| format!("invalid address {addr:?}: missing ']'"))?;
        if host.is_empty() {
            return Err(format!("invalid address {addr:?}: empty host"));
        }
        let port = match tail {
            "" => DEFAULT_REMOTE_PORT,
            t => parse_port(addr, t.strip_prefix(':').unwrap_or(t))?,
        };
        if !tail.is_empty() && !tail.starts_with(':') {
            return Err(format!("invalid address {addr:?}: expected ':' after ']'"));
        }
        return Ok(format!("[{host}]:{port}"));
    }
    match addr.matches(':').count() {
        0 => Ok(format!("{addr}:{DEFAULT_REMOTE_PORT}")),
        1 => {
            let (host, port) = addr.split_once(':').unwrap_or((addr, ""));
            if host.is_empty() {
                return Err(format!("invalid address {addr:?}: empty host"));
            }
            Ok(format!("{host}:{}", parse_port(addr, port)?))
        }
        // Bare IPv6 literal without brackets: no port can be given.
        _ => Ok(format!("[{addr}]:{DEFAULT_REMOTE_PORT}")),
    }
}

fn parse_port(addr: &str, port: &str) -> Result<u16, String> {
    match port.parse::<u16>() {
        Ok(p) if p != 0 => Ok(p),
        _ => Err(format!("invalid port {port:?} in address {addr:?} (expected 1-65535)")),
    }
}

#[cfg(test)]
mod tests;
