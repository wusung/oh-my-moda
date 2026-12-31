//! `serverUrl` 規則比對（FR-115-09、FR-115-10）。
//!
//! 規則與 server 兩邊先做相同的正規化，再逐段比對；有沒有 `*` 都走同一條路徑。
//! 傳入的字串須已展開 `${VAR}`。

/// 正規化後的 URL。
struct UrlParts {
    /// 小寫。
    scheme: String,
    /// 小寫；不含帳號密碼與結尾的 FQDN 點。
    host: String,
    /// 明寫的 port；等於 scheme 預設 port 時視同沒寫（None）。
    port: Option<String>,
    /// 已化簡 `.`、`..`；沒有寫路徑時為 None。
    path: Option<String>,
    query: Option<String>,
}

fn default_port(scheme: &str) -> Option<&'static str> {
    match scheme {
        "https" | "wss" => Some("443"),
        "http" | "ws" => Some("80"),
        _ => None,
    }
}

impl UrlParts {
    fn parse(url: &str) -> Option<Self> {
        let (scheme, rest) = url.trim().split_once("://")?;
        let scheme = scheme.to_ascii_lowercase();
        // 網址解析器略過多出的 `/`：`https:///*` 的主機是 `*`（AC-115-18，主機變數為空字串）
        let rest = if default_port(&scheme).is_some() { rest.trim_start_matches('/') } else { rest };
        let rest = rest.split_once('#').map_or(rest, |(head, _)| head);
        let (rest, query) = match rest.split_once('?') {
            Some((head, q)) => (head, Some(q).filter(|q| !q.is_empty()).map(str::to_string)),
            None => (rest, None),
        };
        let (authority, path) = match rest.find('/') {
            Some(i) => (&rest[..i], Some(simplify_dots(&rest[i..]))),
            None => (rest, None),
        };
        // 實際連線的主機是最後一個 `@` 之後的部分
        let host_port = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
        let (host, port) = split_port(host_port);
        let host = host.strip_suffix('.').unwrap_or(host).to_ascii_lowercase();
        let port = port.filter(|p| Some(p.as_str()) != default_port(&scheme));
        Some(Self { scheme, host, port, path, query })
    }
}

/// 拆出結尾的 `:<port>`（數字或含 `*`）；`host:` 視同沒寫 port，IPv6 位址內的 `:` 不算。
fn split_port(authority: &str) -> (&str, Option<String>) {
    match authority.rsplit_once(':') {
        Some((host, "")) => (host, None),
        Some((host, p)) if p.bytes().all(|b| b.is_ascii_digit() || b == b'*') => {
            let trimmed = p.trim_start_matches('0');
            (host, Some(if trimmed.is_empty() { "0" } else { trimmed }.to_string()))
        }
        _ => (authority, None),
    }
}

/// 化簡以 `/` 開頭的路徑中的 `.`、`..`；連續的 `/` 與百分號編碼保持原樣。
fn simplify_dots(path: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    let mut segments = path[1..].split('/').peekable();
    while let Some(seg) = segments.next() {
        let is_dot = matches!(seg, "." | "..");
        if seg == ".." {
            out.pop();
        }
        if !is_dot {
            out.push(seg);
        } else if segments.peek().is_none() {
            out.push(""); // `/a/.`、`/a/b/..` 以 `/` 結尾
        }
    }
    format!("/{}", out.join("/"))
}

/// 忽略路徑結尾的 `/`；只有 `/` 時保留。
fn trim_path(path: &str) -> &str {
    match path.trim_end_matches('/') {
        "" => "/",
        trimmed => trimmed,
    }
}

fn port_matches(rule: &UrlParts, server: &UrlParts) -> bool {
    match &rule.port {
        Some(p) => glob_match(p, server.port.as_deref().or(default_port(&server.scheme)).unwrap_or("")),
        // 沒寫 port：host 含 `*` 比對所有 port，否則只比對 server scheme 的預設 port
        None => rule.host.contains('*') || server.port.is_none(),
    }
}

fn path_matches(rule: &UrlParts, server: &UrlParts) -> bool {
    let rule_path = match (&rule.path, &rule.query) {
        (None, None) => return true, // 沒有路徑：比對該 host 的所有路徑
        (path, _) => trim_path(path.as_deref().unwrap_or("/")),
    };
    let server_path = server.path.as_deref().unwrap_or("/");
    // 原樣也比一次：`/api/*` 要比對 `/api/`，但不比對 `/api`
    let path_ok = glob_match(rule_path, trim_path(server_path)) || glob_match(rule_path, server_path);
    let query_ok = match (&rule.query, &server.query) {
        (None, _) => true,
        (Some(r), Some(s)) => glob_match(r, s),
        (Some(_), None) => false,
    };
    path_ok && query_ok
}

/// 白名單的路徑比對：不忽略結尾的 `/` 與查詢字串（REQ-295 FR-295-05）。
fn path_allows(rule: &UrlParts, server: &UrlParts) -> bool {
    let rule_path = match (&rule.path, &rule.query) {
        (None, None) => return true,
        (path, _) => path.as_deref().unwrap_or("/"),
    };
    let query_ok = match (&rule.query, &server.query) {
        (None, None) => true,
        (None, Some(_)) => rule_path.ends_with('*'),
        (Some(r), s) => s.as_deref().is_some_and(|s| glob_match(r, s)),
    };
    query_ok && glob_match(rule_path, server.path.as_deref().unwrap_or("/"))
}

/// 黑名單的 `serverUrl` 規則是否命中 server 的 URL。
pub(super) fn url_matches(rule: &str, server: &str) -> bool {
    matches_with(rule, server, path_matches)
}

/// 白名單的 `serverUrl` 規則是否放行 server 的 URL；路徑比對較嚴。
pub(super) fn url_allows(rule: &str, server: &str) -> bool {
    matches_with(rule, server, path_allows)
}

/// 兩個伺服器網址正規化後是否相同（沒有路徑等於 `/`；不做 `*` 比對）。任一邊不是 `scheme://…` 時比原字串。
pub(crate) fn same_url(a: &str, b: &str) -> bool {
    let (Some(x), Some(y)) = (UrlParts::parse(a), UrlParts::parse(b)) else {
        return a.trim() == b.trim();
    };
    let path = |p: &UrlParts| p.path.clone().unwrap_or_else(|| "/".to_string());
    x.scheme == y.scheme && x.host == y.host && x.port == y.port && path(&x) == path(&y) && x.query == y.query
}

/// 任一邊不是 `scheme://…` 時，以原字串比對。
fn matches_with(rule: &str, server: &str, path_ok: fn(&UrlParts, &UrlParts) -> bool) -> bool {
    let (Some(r), Some(s)) = (UrlParts::parse(rule), UrlParts::parse(server)) else {
        return glob_match(rule.trim(), server.trim());
    };
    glob_match(&r.scheme, &s.scheme) && glob_match(&r.host, &s.host) && port_matches(&r, &s) && path_ok(&r, &s)
}

/// `*` 匹配任意字元序列（含空字串與 `/`），其餘字元精確比對。
fn glob_match(pattern: &str, value: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let v: Vec<char> = value.chars().collect();
    let mut pi = 0;
    let mut vi = 0;
    let mut star: Option<usize> = None;
    let mut star_v = 0;
    while vi < v.len() {
        if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            star_v = vi;
            pi += 1;
        } else if pi < p.len() && p[pi] == v[vi] {
            pi += 1;
            vi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            star_v += 1;
            vi = star_v;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

#[cfg(test)]
mod tests;
