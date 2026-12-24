# D-245-2（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** D-245（High）第二步：`ALL_PROXY` 無法解析時，要經過它的請求失敗，不改為直接連線（REQ-327 FR-327-09）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-245-2-swe-ommd`（分支 `D-245-2-swe-ommd`，已建好）。

## 需求
- `ALL_PROXY`、`all_proxy` 無法解析時照常啟動；請求要經過它才失敗，`-p` 以 exit 1 結束，不重試（K5）。
- `NO_PROXY` 涵蓋端點時直接連線（K5b）；已設可用的 `HTTP_PROXY` 時使用它（K5c）。
- 錯誤訊息含變數名稱與正確格式，不含變數的值。
- 不做：HTTP hook 的連線、socks5 等不支援的協定（SA-376）。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 6 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-245-2-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/tls/proxy_guard.rs`
```
//! D-245（REQ-327 FR-327-09）：代理網址無法解析時，要經過它的請求失敗，不改為直接連線。
//!
//! `reqwest` 會略過無法解析的代理變數而直接連線。這裡改用一個不存在的代理主機，
//! 由 [`Resolver`] 直接回報 [`InvalidProxy`]，不查詢 DNS。`NO_PROXY` 涵蓋的主機照常直接連線。

use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use reqwest::{ClientBuilder, NoProxy, Proxy, Url};
use std::error::Error;
use std::sync::Arc;

const VARS: [&str; 6] = ["HTTP_PROXY", "http_proxy", "HTTPS_PROXY", "https_proxy", "ALL_PROXY", "all_proxy"];

/// 請求要經過的代理網址無法解析。訊息不含變數的值，因為可能有帳號密碼。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InvalidProxy(&'static str);

impl std::fmt::Display for InvalidProxy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} is not a valid proxy URL; use the form http://proxy.example.com:8080 (no request was sent)", self.0)
    }
}

impl Error for InvalidProxy {}

/// 某個協定的請求要用的代理。
#[derive(Debug, PartialEq)]
enum Choice {
    Direct,
    Use(String),
    Invalid(InvalidProxy),
}

/// 變數都有效時不更動 `builder`，由 `reqwest` 自己讀取。
pub(super) fn apply(builder: ClientBuilder) -> ClientBuilder {
    let env = |name: &str| std::env::var_os(name).map(|v| v.to_string_lossy().into_owned());
    let (http, https) = (choose(["HTTP_PROXY", "http_proxy"], env), choose(["HTTPS_PROXY", "https_proxy"], env));
    if ![&http, &https].iter().any(|c| matches!(c, Choice::Invalid(_))) {
        return builder;
    }
    // 不支援的協定（例如 `socks5`）略過，由 SA-376 處理。
    let http = http.address().and_then(|url| Proxy::http(url).ok());
    let https = https.address().and_then(|url| Proxy::https(url).ok());
    let proxies = http.into_iter().chain(https).map(|proxy| proxy.no_proxy(NoProxy::from_env()));
    proxies.fold(builder.dns_resolver(Arc::new(Resolver)), ClientBuilder::proxy)
}

impl Choice {
    fn address(self) -> Option<String> {
        match self {
            Choice::Direct => None,
            Choice::Use(url) => Some(url),
            Choice::Invalid(invalid) => Some(format!("http://{}", invalid.host())),
        }
    }
}

impl InvalidProxy {
    /// 代表這個變數的主機名稱；`.invalid` 保證不是真實的主機。
    fn host(self) -> String {
        let index = VARS.iter().position(|name| *name == self.0).unwrap_or_default();
        format!("ommd-proxy-variable-{index}.invalid")
    }
}

/// 該協定的變數優先，沒有值才看 `ALL_PROXY`；空值等於沒有設定。
fn choose(own: [&'static str; 2], env: impl Fn(&str) -> Option<String>) -> Choice {
    let set = |name: &'static str| env(name).filter(|v| !v.trim().is_empty()).map(|v| (name, v));
    match own.into_iter().chain(["ALL_PROXY", "all_proxy"]).find_map(set) {
        None => Choice::Direct,
        Some((_, value)) if is_valid(value.trim()) => Choice::Use(value.trim().to_string()),
        Some((name, _)) => Choice::Invalid(InvalidProxy(name)),
    }
}

/// 沒有協定的 `主機:連接埠` 視為 `http://`。
fn is_valid(value: &str) -> bool {
    let url = if value.contains("://") { Url::parse(value) } else { Url::parse(&format!("http://{value}")) };
    url.is_ok_and(|url| url.has_host())
}

/// 代表無效變數的主機回報錯誤，其他主機照常由系統解析。
struct Resolver;

impl Resolve for Resolver {
    fn resolve(&self, name: Name) -> Resolving {
        let host = name.as_str().to_string();
        Box::pin(async move {
            if let Some(invalid) = VARS.map(InvalidProxy).into_iter().find(|v| v.host() == host) {
                return Err(invalid.into());
            }
            let found: Vec<_> = tokio::net::lookup_host((host, 0)).await?.collect();
            Ok(Box::new(found.into_iter()) as Addrs)
        })
    }
}

/// 請求失敗是因為代理網址無法解析時，回傳原因。
pub fn invalid_proxy(error: &reqwest::Error) -> Option<InvalidProxy> {
    let mut source = error.source();
    while let Some(cause) = source {
        if let Some(invalid) = cause.downcast_ref::<InvalidProxy>() {
            return Some(*invalid);
        }
        source = cause.source();
    }
    None
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-245-2-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/tls/proxy_guard/tests.rs`
```
use super::*;

const HTTP: [&str; 2] = ["HTTP_PROXY", "http_proxy"];

fn pick(vars: &[(&str, &str)]) -> Choice {
    choose(HTTP, |name| vars.iter().find(|(n, _)| *n == name).map(|(_, v)| v.to_string()))
}

fn invalid(name: &'static str) -> Choice {
    Choice::Invalid(InvalidProxy(name))
}

#[test]
fn own_variable_wins_over_all_proxy() {
    assert_eq!(pick(&[]), Choice::Direct);
    assert_eq!(pick(&[("ALL_PROXY", " "), ("HTTP_PROXY", "")]), Choice::Direct);
    assert_eq!(pick(&[("ALL_PROXY", "http://p:port")]), invalid("ALL_PROXY"));
    assert_eq!(pick(&[("all_proxy", "http://p:port")]), invalid("all_proxy"));
    assert_eq!(pick(&[("ALL_PROXY", "http://p:port"), ("http_proxy", "p:8080")]), Choice::Use("p:8080".to_string()));
    assert_eq!(pick(&[("ALL_PROXY", "p:8080"), ("HTTP_PROXY", "http://")]), invalid("HTTP_PROXY"));
}

#[test]
fn unsupported_schemes_are_not_invalid() {
    assert_eq!(pick(&[("ALL_PROXY", "socks5://p:1080")]), Choice::Use("socks5://p:1080".to_string()));
}
```

## 步驟 3：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-245-2-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d245_invalid_all_proxy.rs`
```
//! D-245（REQ-327 AC-327-09 的 K5、K5b、K5c）：`ALL_PROXY` 無法解析時，要經過它的請求失敗。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::{start_stub, Bodies, Sandbox};
use std::process::Output;

const BAD: &str = "http://fakeuser:fakepass@proxy.invalid:port";

fn count(bodies: &Bodies) -> usize {
    bodies.lock().unwrap().len()
}

fn text(out: &Output) -> String {
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(!stderr.contains("fakeuser") && !stderr.contains("fakepass"), "{stderr}");
    stderr
}

/// K5：不改為直接連線，也不重試。
#[test]
fn requests_through_it_fail() {
    for name in ["ALL_PROXY", "all_proxy"] {
        for scheme in ["http", "https"] {
            let (port, bodies) = start_stub();
            let sandbox = Sandbox::without_servers();
            let mut cmd = sandbox.command(port);
            cmd.env("OMMD_BASE_URL", format!("{scheme}://127.0.0.1:{port}")).env(name, BAD).env("NO_PROXY", "");
            let out = cmd.args(["-p", "go"]).output().unwrap();
            let stderr = text(&out);
            assert_eq!(out.status.code(), Some(1), "{name} {scheme}: {stderr}");
            assert!(stderr.contains(name) && stderr.contains("http://proxy.example.com"), "{stderr}");
            assert_eq!(count(&bodies), 0, "{name} {scheme}");
        }
    }
}

/// K5b：`NO_PROXY` 涵蓋端點時直接連線。
#[test]
fn no_proxy_still_connects_directly() {
    let (port, bodies) = start_stub();
    let sandbox = Sandbox::without_servers();
    let out = sandbox.command(port).env("ALL_PROXY", BAD).args(["-p", "go"]).output().unwrap();
    assert!(out.status.success(), "{}", text(&out));
    assert!(count(&bodies) > 0);
}

/// K5c：另設可用的 `HTTP_PROXY` 時使用它。
#[test]
fn valid_http_proxy_is_used_instead() {
    let ((endpoint, direct), (proxy, proxied)) = (start_stub(), start_stub());
    let sandbox = Sandbox::without_servers();
    let mut cmd = sandbox.command(endpoint);
    cmd.env("ALL_PROXY", BAD).env("HTTP_PROXY", format!("http://127.0.0.1:{proxy}")).env("NO_PROXY", "");
    let out = cmd.args(["-p", "go"]).output().unwrap();
    assert!(out.status.success(), "{}", text(&out));
    assert!(count(&direct) == 0 && count(&proxied) > 0);
}
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/D-245-2-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/tls.rs`（3 處，用 Edit）

1. 舊：
```
mod policy;
mod redirect;
```
新：
```
mod policy;
mod proxy_guard;
mod redirect;
```

2. 舊：
```
pub use redirect::{
```
新：
```
pub use proxy_guard::{InvalidProxy, invalid_proxy};
pub use redirect::{
```

3. 舊：
```
/// 套用 CA 憑證政策、信任系統憑證庫的 `reqwest::ClientBuilder`。
pub fn client_builder() -> reqwest::ClientBuilder {
    reqwest::Client::builder().use_preconfigured_tls(client_config().as_ref().clone())
}
```
新：
```
/// 套用 CA 憑證政策、信任系統憑證庫的 `reqwest::ClientBuilder`。
/// 代理網址無法解析時，要經過它的請求會失敗（D-245）。
pub fn client_builder() -> reqwest::ClientBuilder {
    proxy_guard::apply(reqwest::Client::builder().use_preconfigured_tls(client_config().as_ref().clone()))
}
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/D-245-2-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/client_timeouts.rs`（1 處，用 Edit）

1. 舊：
```
            return anyhow::Error::new(refused);
        }
```
新：
```
            return anyhow::Error::new(refused);
        }
        // 不是 TransportError，所以不重試。
        if let Some(invalid) = crate::tls::invalid_proxy(e) {
            return anyhow::Error::new(invalid);
        }
```

## 步驟 6：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's{`ALL_PROXY` 尚未檢查。}{`ALL_PROXY`（含小寫）無法解析時，ommd 照常啟動，但要經過它的請求會失敗，不會改為直接連線；`NO_PROXY` 涵蓋的主機，或已設定對應的 `HTTP_PROXY`、`HTTPS_PROXY` 時不受影響。HTTP hook 的連線尚未檢查 `ALL_PROXY`。}' /home/ubuntu/Workspace/oh-my-moda-wt/D-245-2-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-245-2-swe-ommd diff --stat docs/usage.md`，應為 2 行修改（1 新增、1 刪除）。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 7：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-245-2-swe-ommd status --short`（應為 3 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-245-2-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-245-2-swe-ommd commit -m 'D-245: ALL_PROXY 無法解析時請求失敗，不改為直接連線（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-245-2-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-245-2-swe-ommd show --stat HEAD`（應為 6 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/D-245-2-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit 22e32ed1d61c1e7b4480010e75892772a5ffec18；第 4 項原始輸出：
---SHOW---
commit 22e32ed1d61c1e7b4480010e75892772a5ffec18
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 11:10:32 2026 +0800

    D-245: ALL_PROXY 無法解析時請求失敗，不改為直接連線（試跑）

 docs/usage.md                                      |   2 +-
 .../oh-my-moda-cli/tests/d245_invalid_all_proxy.rs |  61 ++++++++++++
 .../crates/oh-my-moda-model/src/client_timeouts.rs |   4 +
 oh-my-moda/crates/oh-my-moda-model/src/tls.rs      |   5 +-
 .../crates/oh-my-moda-model/src/tls/proxy_guard.rs | 110 +++++++++++++++++++++
 .../oh-my-moda-model/src/tls/proxy_guard/tests.rs  |  26 +++++
 6 files changed, 206 insertions(+), 2 deletions(-)
未跑測試（交接單規定不跑 cargo、不執行 ommd）。
