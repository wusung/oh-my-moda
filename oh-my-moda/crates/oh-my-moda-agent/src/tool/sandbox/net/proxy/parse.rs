//! proxy 的請求解析（SA-336 裁決 4）：`CONNECT` 與 absolute-form 的一般 HTTP 請求。
//!
//! 主機名稱的字元檢查在 `rules::normalize_host`；這裡負責請求形狀、控制字元與 URL 結尾。

/// 解析後的請求。`headers` 為原始標頭行（不含第一行）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    Connect { host: String, port: u16 },
    Absolute {
        method: String,
        host: String,
        port: u16,
        /// 路徑與查詢字串，至少為 `/`；`#` 之後不送出。
        path: String,
        version: String,
        headers: Vec<String>,
        body_len: u64,
    },
}

/// 解析請求的第一行與標頭。錯誤訊息給回應用。
pub fn parse_request(head: &str) -> Result<Request, &'static str> {
    let lines: Vec<&str> = head.split("\r\n").collect();
    // 裸 `\r`、`\n` 會被寬鬆的上游當成行尾，夾帶第二個請求（SA-336 審查 2）：任何控制字元（tab 除外）一律拒絕。
    if lines.iter().any(|l| l.chars().any(|c| c.is_control() && c != '\t')) {
        return Err("標頭含控制字元");
    }
    let mut lines = lines.into_iter();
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
    // 主機到 `/`、`?`、`#` 任一個為止（SA-336 審查 1）：`http://a.test?.example.com` 的主機是 `a.test`，路徑是 `/?.example.com`。
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(end);
    let tail = tail.split('#').next().unwrap_or_default();
    let path = match tail {
        "" => "/".to_string(),
        t if t.starts_with('/') => t.to_string(),
        t => format!("/{t}"),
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
    Ok(Request::Absolute {
        method: method.to_string(),
        host,
        port,
        path,
        version: version.to_string(),
        headers,
        body_len: body_len.unwrap_or(0),
    })
}

/// 分開 `host`、`[v6]`、`host:port`；沒有連接埠時用 `default`。主機以小寫回傳。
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

/// URL 的 authority：連接埠為 80 時省略；IPv6 加括號。
pub fn url_authority(host: &str, port: u16) -> String {
    let host = if host.contains(':') { format!("[{host}]") } else { host.to_string() };
    if port == 80 { host } else { format!("{host}:{port}") }
}

fn strip_prefix_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    s.get(..prefix.len()).filter(|head| head.eq_ignore_ascii_case(prefix)).map(|_| &s[prefix.len()..])
}

/// 標準 base64（含補位），用於 `Proxy-Authorization: Basic`。
pub fn base64(input: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(ALPHABET[((n >> (18 - 6 * i)) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// `%XX` 解碼（帳密中的特殊字元）。無效的跳脫原樣保留。
pub fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Some(v) = s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
