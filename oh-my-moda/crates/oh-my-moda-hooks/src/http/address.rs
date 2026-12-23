//! 實際連線位址的檢查（FR-305-10）：連結本機、雲端 metadata 與保留位址一律擋下，
//! loopback 與私有網段放行（與 Claude Code 相同）。
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use url::{Host, Url};

/// 不在連結本機範圍內的雲端 metadata 位址：Alibaba、Azure、Oracle。
const METADATA_V4: &[Ipv4Addr] =
    &[Ipv4Addr::new(100, 100, 100, 200), Ipv4Addr::new(168, 63, 129, 16), Ipv4Addr::new(192, 0, 0, 192)];
/// AWS 與 GCP 的 IPv6 metadata（位於私有網段）。
const METADATA_V6: &[Ipv6Addr] =
    &[Ipv6Addr::new(0xfd00, 0xec2, 0, 0, 0, 0, 0, 0x254), Ipv6Addr::new(0xfd20, 0xce, 0, 0, 0, 0, 0, 0x254)];

const HINT: &str = "link-local, cloud metadata or reserved address. Use 127.0.0.1 or ::1 for a local server.";

/// 網址的主機就是 IP 時的檢查；不論之後是否經 proxy 都要通過（FR-305-15）。
/// 十進位、八進位與十六進位寫法已由 `url` 換成一般 IPv4。
pub(super) fn check_literal(url: &Url) -> Result<(), String> {
    let ip = match url.host() {
        Some(Host::Ipv4(ip)) => IpAddr::V4(ip),
        Some(Host::Ipv6(ip)) => IpAddr::V6(ip),
        _ => return Ok(()),
    };
    if is_forbidden(ip) { Err(format!("HTTP hook blocked: {ip} is a {HINT}")) } else { Ok(()) }
}

/// 名稱解析結果的檢查；只要有一個位址被禁止就整個擋下，不改連其他位址。
pub(super) fn check_resolved(host: &str, addresses: &[SocketAddr]) -> Result<(), String> {
    match addresses.iter().map(SocketAddr::ip).find(|ip| is_forbidden(*ip)) {
        Some(ip) => Err(format!("HTTP hook blocked: {host} resolves to {ip}, which is a {HINT}")),
        None => Ok(()),
    }
}

pub(super) fn is_forbidden(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => forbidden_v4(ip),
        IpAddr::V6(ip) => forbidden_v6(ip),
    }
}

fn forbidden_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    ip.is_link_local()
        || METADATA_V4.contains(&ip)
        || a == 0 // 未指定與「本網路」
        || a >= 224 // multicast、保留、廣播
        || ip.is_documentation()
        || (a, b, c) == (192, 0, 0)
        || (a == 198 && b & 0xfe == 18) // 效能測試
}

fn forbidden_v6(ip: Ipv6Addr) -> bool {
    if ip.is_loopback() {
        return false;
    }
    if let Some(inner) = embedded_v4(ip) {
        return forbidden_v4(inner);
    }
    let s = ip.segments();
    METADATA_V6.contains(&ip)
        || s[0] & 0xffc0 == 0xfe80 // 連結本機
        || s[0] & 0xffc0 == 0xfec0 // 已廢除的 site-local
        || s[0] & 0xff00 == 0xff00 // multicast
        || (s[0] == 0x64 && s[1] == 0xff9b && s[2] == 1) // 本地 NAT64：內嵌位置不固定
        || s[..4] == [0x100, 0, 0, 0] // 丟棄用
        || (s[0] == 0x2001 && s[1] == 0) // Teredo
        || (s[0] == 0x2001 && s[1] == 0xdb8) // 文件用
        || (s[0] == 0x3fff && s[1] & 0xf000 == 0) // 文件用
}

/// 內嵌的 IPv4：對應（`::ffff:0:0/96`）、相容（`::/96`，含 `::`）、轉譯（`::ffff:0:0:0/96`）、
/// NAT64（`64:ff9b::/96`）與 6to4（`2002::/16`）。
fn embedded_v4(ip: Ipv6Addr) -> Option<Ipv4Addr> {
    let s = ip.segments();
    let v4 = |high: u16, low: u16| Ipv4Addr::from(u32::from(high) << 16 | u32::from(low));
    match s {
        [0, 0, 0, 0, 0, 0 | 0xffff, high, low]
        | [0, 0, 0, 0, 0xffff, 0, high, low]
        | [0x64, 0xff9b, 0, 0, 0, 0, high, low]
        | [0x2002, high, low, ..] => Some(v4(high, low)),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
