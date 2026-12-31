//! 網路規則（SA-336，FR-073-03）：主機正規化與允許判斷。純函式，不做 IO。
//!
//! 判斷順序（先符合者為準）：拒絕清單 → 允許清單 → `strictAllowlist`／`allowManagedDomainsOnly` 拒絕
//! → 使用者在本次會話的同意 → 依權限模式。名稱解析到回送或未指定位址時，除 localhost 類名稱與 bypassPermissions 外一律拒絕。

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::str::FromStr;

use oh_my_moda_config::settings::sandbox::SandboxSettings;
use oh_my_moda_config::settings::PermissionMode;

/// 每次判斷使用的規則快照（命令啟動時固定）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rules {
    pub allowed: Vec<String>,
    pub denied: Vec<String>,
    /// `permissions.deny` 中的 `SandboxNetworkAccess(domain:…)` / `WebFetch(domain:…)` 拒絕樣式，
    /// 等同 `deniedDomains`，優先於任何允許（SA-336 B-4）。
    pub permission_denied: Vec<String>,
    /// 使用者在本次會話中同意的網域。排在 `strict`、`managed_only` 之後判斷，不能越過它們（SA-336 批次 2b）。
    pub granted: Vec<String>,
    /// 生效的 `strictAllowlist`（只採用信任層，見 `SandboxTrusted`）。
    pub strict: bool,
    /// 生效的 `allowManagedDomainsOnly`。
    pub managed_only: bool,
}

impl Rules {
    pub fn from_settings(settings: &SandboxSettings) -> Self {
        Self {
            allowed: settings
                .network
                .allowed_domains
                .clone()
                .into_iter()
                .chain(settings.trusted.network_allow.clone())
                .collect(),
            denied: settings.network.denied_domains.clone(),
            permission_denied: settings.trusted.network_deny.clone(),
            granted: Vec::new(),
            strict: settings.trusted.strict_allowlist,
            managed_only: settings.trusted.managed_domains_only,
        }
    }
}

/// 正規化後的目標主機。`name` 為小寫、無結尾 `.` 的文字；IP 位址的 `name` 為標準寫法。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Host {
    pub name: String,
    /// 目標為 IP 位址（含各種寫法）時的標準位址；名稱時為 `None`。
    pub ip: Option<IpAddr>,
}

/// 拒絕原因；每個都對應一個設定鍵（NFR-073-04）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// 符合 `network.deniedDomains`。
    Denied,
    /// 未列入 `network.allowedDomains`（非 bypassPermissions），也不會詢問。
    NotAllowed,
    /// 未列入 `network.allowedDomains`；回合結束後詢問使用者。
    AwaitingUser,
    /// `network.strictAllowlist` 為 true，不詢問。
    Strict,
    /// `network.allowManagedDomainsOnly` 為 true，只承認 managed 的項目。
    ManagedOnly,
    /// `permissions.deny` 中的 `SandboxNetworkAccess(domain:…)` / `WebFetch(domain:…)` 拒絕主機。
    PermissionDenied,
    /// auto 模式的分類器拒絕。
    ClassifierDenied,
    /// auto 模式的分類器無法使用，或一個命令詢問的目標過多。
    ClassifierUnavailable,
    /// 列入允許清單，但名稱解析到回送或未指定位址（非 localhost 類名稱）。
    LoopbackName,
}

impl Reason {
    /// 負責此原因的設定鍵。
    pub fn key(self) -> &'static str {
        match self {
            Self::Denied => "sandbox.network.deniedDomains",
            Self::NotAllowed | Self::AwaitingUser | Self::LoopbackName | Self::ClassifierDenied | Self::ClassifierUnavailable => {
                "sandbox.network.allowedDomains"
            }
            Self::Strict => "sandbox.network.strictAllowlist",
            Self::ManagedOnly => "sandbox.network.allowManagedDomainsOnly",
            Self::PermissionDenied => "permissions.deny",
        }
    }

    /// 給模型與使用者看的原因（不含主機名稱）。
    pub fn text(self) -> &'static str {
        match self {
            Self::Denied => "host is on the deny list",
            Self::NotAllowed => "host is not on the allow list",
            Self::AwaitingUser => "host is not on the allow list; waiting for the user to decide",
            Self::Strict => "host is not on the allow list (strictAllowlist)",
            Self::ManagedOnly => "host is not on the managed allow list (allowManagedDomainsOnly)",
            Self::PermissionDenied => "host is blocked by permissions.deny",
            Self::ClassifierDenied => "denied by the auto mode classifier",
            Self::ClassifierUnavailable => "the auto mode classifier could not decide",
            Self::LoopbackName => "name resolves to a loopback or unspecified address",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    Deny(Reason),
    /// auto 模式下未列入的主機，由呼叫端詢問分類器。
    Judge,
    /// 未列入的主機，可以詢問使用者；呼叫端一律先拒絕這次連線。
    Ask,
}

/// 主機名稱的長度上限（DNS 的完整名稱上限；超過者拒絕，避免工具結果被長名稱塞滿，SA-336 審查 2）。
pub const MAX_NAME_LEN: usize = 253;

/// 主機字串正規化：去掉 `[]`、小寫、去掉結尾 `.`；IP 的各種寫法（`127.1`、`2130706433`、`0x7f000001`、
/// `[::ffff:127.0.0.1]`）轉成標準位址。空字串回 `None`。
pub fn normalize_host(raw: &str) -> Option<Host> {
    let trimmed = raw.trim();
    let inner = trimmed.strip_prefix('[').and_then(|s| s.strip_suffix(']')).unwrap_or(trimmed);
    let lower = inner.to_ascii_lowercase();
    let name = lower.trim_end_matches('.');
    if name.is_empty() {
        return None;
    }
    if let Some(ip) = parse_ip(name) {
        return Some(Host { name: ip.to_string(), ip: Some(ip) });
    }
    // 名稱只接受 LDH 與 `_`；`?`、`#`、`%`、`\`、控制字元等一律拒絕，判斷與連線才會對應同一個主機（SA-336 審查 1）。
    let valid = name.len() <= MAX_NAME_LEN && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-' || b == b'_');
    valid.then(|| Host { name: name.to_string(), ip: None })
}

/// 標準 IPv6 寫法，或 inet_aton 的 IPv4 寫法（1～4 段，各段為十進位、`0` 開頭的八進位或 `0x` 的十六進位）。
fn parse_ip(s: &str) -> Option<IpAddr> {
    if let Ok(v6) = Ipv6Addr::from_str(s) {
        return Some(match v6.to_ipv4_mapped() {
            Some(v4) => IpAddr::V4(v4),
            None => IpAddr::V6(v6),
        });
    }
    if let Ok(v4) = Ipv4Addr::from_str(s) {
        return Some(IpAddr::V4(v4));
    }
    parse_inet_aton(s).map(IpAddr::V4)
}

fn parse_inet_aton(s: &str) -> Option<Ipv4Addr> {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.is_empty() || parts.len() > 4 {
        return None;
    }
    let values = parts.iter().map(|p| parse_aton_part(p)).collect::<Option<Vec<u64>>>()?;
    // 最後一段填滿剩餘的位元組；前面各段各佔一個位元組。
    let (last, head) = values.split_last()?;
    if head.iter().any(|v| *v > 255) {
        return None;
    }
    let bytes_left = 4 - head.len();
    if *last >= 1u64 << (8 * bytes_left) {
        return None;
    }
    let mut out: u64 = 0;
    for (i, v) in head.iter().enumerate() {
        out |= v << (8 * (3 - i));
    }
    out |= last;
    Some(Ipv4Addr::from(out as u32))
}

/// 先確認每個字元都屬於該進位，再解析；`from_str_radix` 會接受開頭的 `+`（SA-336 lead 審查 3）。
fn parse_aton_part(p: &str) -> Option<u64> {
    if p.is_empty() {
        return None;
    }
    if let Some(hex) = p.strip_prefix("0x") {
        if hex.is_empty() {
            return Some(0);
        }
        return hex.bytes().all(|b| b.is_ascii_hexdigit()).then(|| u64::from_str_radix(hex, 16).ok()).flatten();
    }
    if p.len() > 1 && p.starts_with('0') {
        let oct = &p[1..];
        return oct.bytes().all(|b| (b'0'..=b'7').contains(&b)).then(|| u64::from_str_radix(oct, 8).ok()).flatten();
    }
    if p.bytes().all(|b| b.is_ascii_digit()) {
        return p.parse::<u64>().ok();
    }
    None
}

/// 規則是否符合目標主機與連接埠（FR-073-03 網域寫法）。
///
/// - 完整主機名稱只符合該主機；`*.example.com` 只符合子網域，不符合 apex。
/// - `:port` 可省略，省略時符合所有連接埠；IPv6 寫成 `[::1]`。
/// - `*` 不在開頭的 `*.` 形式，或其他位置出現的 `*`，不符合任何主機。
/// - 規則結尾的 `.` 忽略。
pub fn pattern_matches(pattern: &str, host: &Host, port: u16) -> bool {
    let Some((host_part, port_part)) = split_port(pattern.trim()) else { return false };
    if port_part.is_some_and(|want| want != port) {
        return false;
    }
    host_pattern_matches(host_part, host)
}

/// 主機名稱是否在允許清單內（忽略連接埠）：`ommd sandbox` 的狀態顯示用。
pub fn host_listed(patterns: &[String], name: &str) -> bool {
    let Some(host) = normalize_host(name) else { return false };
    patterns.iter().any(|p| split_port(p.trim()).is_some_and(|(hp, _)| host_pattern_matches(hp, &host)))
}

/// 規則的主機部分（不含連接埠）是否符合目標主機。
fn host_pattern_matches(host_part: &str, host: &Host) -> bool {
    let lower = host_part.to_ascii_lowercase();
    let lower = lower.trim_end_matches('.');
    if lower.is_empty() {
        return false;
    }
    if let Some(ip) = parse_ip(lower) {
        return host.ip == Some(ip);
    }
    if let Some(suffix) = lower.strip_prefix("*.") {
        if suffix.is_empty() || suffix.contains('*') || host.ip.is_some() {
            return false;
        }
        return host.name.len() > suffix.len() + 1 && host.name.ends_with(&format!(".{suffix}"));
    }
    if lower.contains('*') {
        return false;
    }
    host.ip.is_none() && host.name == lower
}

/// 分開主機與可選的連接埠。`[v6]:port`、`host:port` 與沒有連接埠的寫法；連接埠非數字時回 `None`。
fn split_port(p: &str) -> Option<(&str, Option<u16>)> {
    if let Some(rest) = p.strip_prefix('[') {
        let (inner, after) = rest.split_once(']')?;
        return match after {
            "" => Some((inner, None)),
            _ => Some((inner, Some(after.strip_prefix(':')?.parse().ok()?))),
        };
    }
    match p.matches(':').count() {
        0 => Some((p, None)),
        1 => {
            let (h, port) = p.split_once(':')?;
            Some((h, Some(port.parse().ok()?)))
        }
        _ => Some((p, None)), // 未加括號的 IPv6 位址，沒有連接埠
    }
}

/// 名稱是否為 localhost 類（`localhost`、`*.localhost`）。
pub fn is_localhost_class(name: &str) -> bool {
    name == "localhost" || name.ends_with(".localhost")
}

/// 名稱解析到回送或未指定位址，而且名稱本身不是 localhost 類。
/// AAAA 的 `::ffff:127.0.0.1` 先 `to_canonical()` 再判斷，否則會繞過（SA-336 lead 審查 1）。
fn resolves_to_local(host: &Host, resolved: &[IpAddr]) -> bool {
    host.ip.is_none()
        && !is_localhost_class(&host.name)
        && resolved.iter().map(|a| a.to_canonical()).any(|a| a.is_loopback() || a.is_unspecified())
}

/// 允許清單已命中後的回送檢查：名稱解析到回送位址時拒絕，但 `bypassPermissions`
/// 在非 strict／非 managed 模式下放寬（SA-336 lead 審查 2）。
/// `proxy` 在先判斷規則、再解析的流程中使用（先以空解析結果判斷規則，通過後再解析並在此檢查）。
pub fn check_loopback_after_allow(
    rules: &Rules,
    mode: PermissionMode,
    host: &Host,
    resolved: &[IpAddr],
) -> bool {
    let bypass = mode == PermissionMode::BypassPermissions;
    let relaxed = bypass && !rules.strict && !rules.managed_only;
    resolves_to_local(host, resolved) && !relaxed
}

/// 依判斷順序決定一個連線（FR-073-03）。`resolved` 為名稱解析的結果（IP 目標時為空）。
pub fn decide(rules: &Rules, mode: PermissionMode, host: &Host, port: u16, resolved: &[IpAddr]) -> Verdict {
    // 權限規則拒絕（SandboxNetworkAccess/WebFetch domain deny）等同 deniedDomains，優先於允許。
    // `domain:*` 拒絕所有主機（`*` 在 pattern_matches 中不符合任何主機，故單獨處理）。
    if rules
        .permission_denied
        .iter()
        .any(|p| p == "*" || pattern_matches(p, host, port))
    {
        return Verdict::Deny(Reason::PermissionDenied);
    }
    if rules.denied.iter().any(|p| pattern_matches(p, host, port)) {
        return Verdict::Deny(Reason::Denied);
    }
    if rules.allowed.iter().any(|p| pattern_matches(p, host, port)) {
        return if check_loopback_after_allow(rules, mode, host, resolved) {
            Verdict::Deny(Reason::LoopbackName)
        } else {
            Verdict::Allow
        };
    }
    if rules.strict {
        return Verdict::Deny(Reason::Strict);
    }
    if rules.managed_only {
        return Verdict::Deny(Reason::ManagedOnly);
    }
    if rules.granted.iter().any(|p| pattern_matches(p, host, port)) {
        return Verdict::Allow; // 解析後的回送檢查由呼叫端另外進行（`check_loopback_after_allow`）
    }
    match mode {
        PermissionMode::BypassPermissions => Verdict::Allow,
        PermissionMode::Auto => Verdict::Judge,
        PermissionMode::Manual | PermissionMode::Accept | PermissionMode::AcceptEdits | PermissionMode::Plan => Verdict::Ask,
        _ => Verdict::Deny(Reason::NotAllowed),
    }
}

#[cfg(test)]
mod tests;
