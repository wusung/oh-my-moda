//! proxy 的請求解析（SA-336 裁決 4）：`CONNECT` 與 absolute-form 的一般 HTTP 請求。

/// 解析後的請求。`headers` 為原始標頭行（不含第一行）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    Connect { host: String, port: u16 },
    Absolute {
        method: String,
        host: String,
        port: u16,
        /// `Host` 標頭與絕對網址使用的 authority（主機與非預設連接埠）。
        authority: String,
        /// 路徑與查詢字串，至少為 `/`。
        path: String,
        version: String,
        headers: Vec<String>,
        body_len: u64,
    },
}

/// 解析請求的第一行與標頭。錯誤訊息給回應用。
pub fn parse_request(head: &str) -> Result<Request, &'static str> {
    let mut lines = head.split("\r\n");
    let first = lines.next().unwrap_or_default();
    let mut parts = first.split(' ');
    let (method, target, version) = match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(m), Some(t), Some(v), None) if !m.is_empty() && !t.is_empty() => (m, t, v),
        _ => return Err("請求行格式錯誤"),
    };
    if version != "HTTP/1.1" && version != "HTTP/1.0" {
        return Err("只支援 HTTP/1.0 與 HTTP/1.1");
    }
    if method.eq_ignore_ascii_case("CONNECT") {
        let (host, port) = split_authority(target, None).ok_or("CONNECT 的目標必須是 host:port")?;
        return Ok(Request::Connect { host, port });
    }
    let rest = strip_prefix_ci(target, "http://").ok_or(if strip_prefix_ci(target, "https://").is_some() {
        "https 目標請用 CONNECT"
    } else {
        "需要 absolute-form 的網址或 CONNECT"
    })?;
    let (authority, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    if authority.contains('@') {
        return Err("網址不可含使用者資訊");
    }
    let (host, port) = split_authority(authority, Some(80)).ok_or("網址的主機或連接埠錯誤")?;
    let mut headers = Vec::new();
    let mut body_len = None;
    for line in lines.filter(|l| !l.is_empty()) {
        let (name, value) = line.split_once(':').ok_or("標頭格式錯誤")?;
        let name = name.trim();
        if name.eq_ignore_ascii_case("transfer-encoding") {
            return Err("不支援 Transfer-Encoding");
        }
        if name.eq_ignore_ascii_case("content-length") {
            let n: u64 = value.trim().parse().map_err(|_| "Content-Length 錯誤")?;
            if body_len.is_some_and(|prev| prev != n) {
                return Err("Content-Length 重複且不一致");
            }
            body_len = Some(n);
        }
        headers.push(line.to_string());
    }
    let authority = if port == 80 { host_for_url(&host) } else { format!("{}:{port}", host_for_url(&host)) };
    Ok(Request::Absolute {
        method: method.to_string(),
        host,
        port,
        authority,
        path: path.to_string(),
        version: version.to_string(),
        headers,
        body_len: body_len.unwrap_or(0),
    })
}

/// 分開 `host`、`[v6]`、`host:port`；沒有連接埠時用 `default`。
pub fn split_authority(s: &str, default: Option<u16>) -> Option<(String, u16)> {
    let (host, port) = if let Some(rest) = s.strip_prefix('[') {
        let (inner, after) = rest.split_once(']')?;
        let port = match after {
            "" => default?,
            _ => after.strip_prefix(':')?.parse().ok()?,
        };
        (inner, port)
    } else {
        match s.matches(':').count() {
            0 => (s, default?),
            1 => {
                let (h, p) = s.split_once(':')?;
                (h, p.parse().ok()?)
            }
            _ => return None, // 未加括號的 IPv6 沒有連接埠
        }
    };
    (!host.is_empty()).then(|| (host.to_ascii_lowercase(), port))
}

/// URL 中的主機：IPv6 需加括號。
fn host_for_url(host: &str) -> String {
    if host.contains(':') { format!("[{host}]") } else { host.to_string() }
}

fn strip_prefix_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    s.get(..prefix.len()).filter(|head| head.eq_ignore_ascii_case(prefix)).map(|_| &s[prefix.len()..])
}
