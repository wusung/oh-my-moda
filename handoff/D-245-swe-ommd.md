# D-245（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** D-245（High）的第一步：`HTTP_PROXY`、`HTTPS_PROXY`（含小寫）無法解析時結束，不改為直接連線（REQ-327 FR-327-09）；不含 `ALL_PROXY`。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-245-swe-ommd`（分支 `D-245-swe-ommd`，已建好）。

## 需求
- 代理網址無法解析時，在送出請求前以結束碼 1 結束；`NO_PROXY` 涵蓋端點時也一樣。
- 訊息含變數名稱與正確格式，不含變數的值。
- 沒有協定的 `主機:連接埠` 視為 `http://`，照常使用。
- 不送出請求的命令（例如 `--version`）不受影響。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 6 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-245-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/proxy_env.rs`
```
//! D-245（REQ-327 FR-327-09）：代理網址無法解析時不得改為直接連線。

use std::ffi::OsString;
use url::Url;

/// 格式錯誤就不送出任何請求的變數。`ALL_PROXY` 只影響要經過它的請求，不在此檢查。
const VARS: [&str; 4] = ["https_proxy", "HTTPS_PROXY", "http_proxy", "HTTP_PROXY"];

/// 有代理網址無法解析時回傳錯誤訊息；訊息不含變數的值，因為可能有帳號密碼。
pub fn startup_error() -> Option<String> {
    invalid_var(|name| std::env::var_os(name)).map(|name| {
        format!("{name} is not a valid proxy URL; use the form http://proxy.example.com:8080 (no request was sent)")
    })
}

fn invalid_var(lookup: impl Fn(&str) -> Option<OsString>) -> Option<&'static str> {
    VARS.into_iter().find(|name| lookup(name).is_some_and(|value| !is_valid(value.to_str())))
}

/// 空值等於沒有設定；沒有協定的 `主機:連接埠` 視為 `http://`。不檢查協定是否支援。
fn is_valid(value: Option<&str>) -> bool {
    let Some(value) = value.map(str::trim) else { return false };
    if value.is_empty() {
        return true;
    }
    let url = if value.contains("://") { Url::parse(value) } else { Url::parse(&format!("http://{value}")) };
    url.is_ok_and(|url| url.has_host())
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-245-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/proxy_env/tests.rs`
```
use super::*;

#[test]
fn checks_the_four_variables() {
    let bad = |target: &'static str| invalid_var(move |name| (name == target).then(|| "http://".into()));
    for name in VARS {
        assert_eq!(bad(name), Some(name));
    }
    for name in ["ALL_PROXY", "all_proxy", "NO_PROXY"] {
        assert_eq!(bad(name), None, "{name}");
    }
}

#[test]
fn accepted_and_rejected_values() {
    for value in ["", " ", "http://p:8080", "https://u:s@p:8080/", "p:8080", "p", "127.0.0.1:3128", "socks5://p:1080"] {
        assert!(is_valid(Some(value)), "{value}");
    }
    for value in ["http://", "http://p:port", "p:99999", "http://[::1", "http://a b:80"] {
        assert!(!is_valid(Some(value)), "{value}");
    }
    assert!(!is_valid(None), "不是 UTF-8");
}
```

## 步驟 3：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-245-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d245_invalid_proxy.rs`
```
//! D-245（REQ-327 AC-327-09 的 P5、P6）：代理網址無法解析時結束，不改為直接連線。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::{start_stub, Sandbox};

const BAD: &str = "http://fakeuser:fakepass@proxy.invalid:port";

/// `NO_PROXY` 涵蓋端點時也一樣結束。
#[test]
fn invalid_proxy_stops_before_any_request() {
    for name in ["HTTPS_PROXY", "https_proxy", "HTTP_PROXY", "http_proxy"] {
        for no_proxy in ["", "127.0.0.1"] {
            let (port, bodies) = start_stub();
            let sandbox = Sandbox::without_servers();
            let mut cmd = sandbox.command(port);
            let out = cmd.env(name, BAD).env("NO_PROXY", no_proxy).args(["-p", "go"]).output().unwrap();
            let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
            assert_eq!(out.status.code(), Some(1), "{name} {stderr}");
            assert!(out.stdout.is_empty() && stderr.contains(name) && stderr.contains("http://proxy.example.com"), "{stderr}");
            assert!(!stderr.contains("fakeuser") && !stderr.contains("fakepass"), "{stderr}");
            assert!(bodies.lock().unwrap().is_empty(), "{name}");
        }
    }
}

#[test]
fn commands_without_requests_still_work() {
    let out = Sandbox::without_servers().command(1).env("HTTPS_PROXY", BAD).arg("--version").output().unwrap();
    assert!(out.status.success());
}

/// 沒有寫 `http://` 時視為 `http://`，經過代理。
#[test]
fn proxy_without_a_scheme_is_used() {
    let ((endpoint, direct), (proxy, proxied)) = (start_stub(), start_stub());
    let sandbox = Sandbox::without_servers();
    let mut cmd = sandbox.command(endpoint);
    let out = cmd.env("HTTP_PROXY", format!("127.0.0.1:{proxy}")).env("NO_PROXY", "").args(["-p", "go"]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(direct.lock().unwrap().is_empty() && !proxied.lock().unwrap().is_empty());
}
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/D-245-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/lib.rs`（1 處，用 Edit）

1. 舊：
```
pub mod plans_dir;
```
新：
```
pub mod plans_dir;
pub mod proxy_env;
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/D-245-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/setup/endpoint_trust.rs`（1 處，用 Edit）

1. 舊：
```
/// 會被拒絕時印出原因並以結束碼 1 結束。
pub(crate) fn exit_if_blocked(settings: &Settings) {
```
新：
```
/// 會被拒絕，或代理網址無法解析（D-245）時，印出原因並以結束碼 1 結束。
pub(crate) fn exit_if_blocked(settings: &Settings) {
    if let Some(error) = oh_my_moda_config::proxy_env::startup_error() {
        eprintln!("ommd: {error}");
        std::process::exit(1);
    }
```

## 步驟 6：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 'BEGIN{$n=chr(10)} s{^- [*][*]代理網址格式錯誤時，ommd 不會警告，而是繞過代理直接連線（D-245，尚無修正版）。[*][*] }{- 代理網址格式錯誤（D-245）：v0.11.0 起（尚未出版），`HTTP_PROXY`、`HTTPS_PROXY`（含小寫）的網址無法解析時，ommd 不送出請求，顯示變數名稱並以結束碼 1 結束。`ALL_PROXY` 尚未檢查。$n- **更早的版本不會警告，而是繞過代理直接連線。** }' /home/ubuntu/Workspace/oh-my-moda-wt/D-245-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-245-swe-ommd diff --stat docs/usage.md`，應為 3 行修改（2 新增、1 刪除）。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 7：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-245-swe-ommd status --short`（應為 3 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-245-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-245-swe-ommd commit -m 'D-245: 代理網址無法解析時結束，不改為直接連線（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-245-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-245-swe-ommd show --stat HEAD`（應為 6 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/D-245-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit 49297ee41475c6b7735c3552dd7cd81ffdcc91a8

第 4 項原始輸出：
```
---\ncommit 49297ee41475c6b7735c3552dd7cd81ffdcc91a8
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 08:07:51 2026 +0800

    D-245: 代理網址無法解析時結束，不改為直接連線（試跑）

 docs/usage.md                                      |  3 +-
 .../oh-my-moda-cli/src/setup/endpoint_trust.rs     | 6 ++-
 .../oh-my-moda-cli/tests/d245_invalid_proxy.rs     | 45 ++++++++++++++++++++++
 oh-my-moda/crates/oh-my-moda-config/src/lib.rs     | 1 +
 .../crates/oh-my-moda-config/src/proxy_env.rs      | 31 +++++++++++++++
 .../oh-my-moda-config/src/proxy_env/tests.rs       | 23 +++++++++++
 6 files changed, 107 insertions(+), 2 deletions(-)
```

測試：未跑測試
