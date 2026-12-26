# SA-316-2（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-316（Medium）第二步：白名單的 `serverUrl` 改用較嚴的路徑比對；黑名單規則的主機為空字串時比對所有主機。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-2-swe-ommd`（分支 `SA-316-2-swe-ommd`，已建好）。

## 需求
- 白名單的 `serverUrl` 不忽略路徑結尾的 `/` 與查詢字串；規則以 `*` 結尾或沒有路徑時照常放行（FR-295-05、AC-295-13）。
- 黑名單維持原本較寬的比對。
- 黑名單規則展開後沒有主機（`https:///*`）時，擋下該 scheme 的所有主機（AC-115-18）。
- 不做：依變數位置檢查變數值（FR-295-06 的位置表）。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 5 個檔案。

## 步驟 1：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-2-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/denied_mcp/allowed.rs`（2 處，用 Edit）

1. 舊：
```
use super::url_match::url_matches;
```
新：
```
use super::url_match::url_allows;
```

2. 舊：
```
is_some_and(|(p, u)| url_matches(&p, u.as_str()))
```
新：
```
is_some_and(|(p, u)| url_allows(&p, u.as_str()))
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-2-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/denied_mcp/url_match.rs`（3 處，用 Edit）

1. 舊：
```
        let scheme = scheme.to_ascii_lowercase();
```
新：
```
        let scheme = scheme.to_ascii_lowercase();
        // 網址解析器略過多出的 `/`：`https:///*` 的主機是 `*`（AC-115-18，主機變數為空字串）
        let rest = if default_port(&scheme).is_some() { rest.trim_start_matches('/') } else { rest };
```

2. 舊：
```
/// `serverUrl` 規則是否命中 server 的 URL。任一邊不是 `scheme://…` 時，以原字串比對。
pub(super) fn url_matches(rule: &str, server: &str) -> bool {
```
新：
```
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

/// 任一邊不是 `scheme://…` 時，以原字串比對。
fn matches_with(rule: &str, server: &str, path_ok: fn(&UrlParts, &UrlParts) -> bool) -> bool {
```

3. 舊：
```
port_matches(&r, &s) && path_matches(&r, &s)
```
新：
```
port_matches(&r, &s) && path_ok(&r, &s)
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-2-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/denied_mcp/url_match/tests.rs`（1 處，用 Edit）

1. 舊：
```
#[test]
fn ac115_10_ports() {
```
新：
```
/// AC-115-18：主機變數為空字串時，規則比對該 scheme 的所有主機。
#[test]
fn ac115_18_empty_host_matches_every_host() {
    check("https:///*", &["https://H/api", "https://ok.test", "https://ok.test:8443/x?y=1"], &["http://H/api"]);
}

/// AC-295-13：白名單不忽略結尾的 `/` 與查詢字串；黑名單忽略。
#[test]
fn ac295_13_allowlist_paths_are_stricter() {
    let same = ["https://a.test/mcp", "https://u:p@a.test/mcp", "https://a.test:443/mcp"];
    let looser = ["https://a.test/mcp/", "https://a.test/mcp?x=1"];
    for url in same {
        assert!(url_allows("https://a.test/mcp", url), "{url}");
    }
    for url in looser {
        assert!(!url_allows("https://a.test/mcp", url), "{url}");
        assert!(url_matches("https://a.test/mcp", url), "{url}");
    }
    assert!(!url_allows("https://a.test/mcp/", "https://a.test/mcp"));
    for rule in ["https://a.test/*", "https://a.test"] {
        assert!(same.iter().chain(&looser).all(|url| url_allows(rule, url)), "{rule}");
    }
    assert!(url_allows("https://a.test/mcp?x=*", "https://a.test/mcp?x=1"));
    assert!(!url_allows("https://a.test/mcp?x=*", "https://a.test/mcp"));
}

#[test]
fn ac115_10_ports() {
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-2-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/denied_mcp/allowed/tests.rs`（1 處，用 Edit）

1. 舊：
```
/// AC-295-09。
```
新：
```
/// FR-295-05：經由設定的完整路徑也使用較嚴的比對。
#[test]
fn url_rules_keep_trailing_slash_and_query() {
    let rules = user(json!([{"serverUrl": "https://a.test/mcp"}]));
    assert!(permits(&rules, true, "x", &http("https://a.test/mcp")));
    assert!(!permits(&rules, true, "x", &http("https://a.test/mcp/")));
    assert!(!permits(&rules, true, "x", &http("https://a.test/mcp?x=1")));
}

/// AC-295-09。
```

## 步驟 5：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's{(名稱由使用者自訂，不能當作安全控制。)$}{$1白名單的 `serverUrl` 不忽略路徑結尾的 `/` 與查詢字串；規則以 `*` 結尾或沒寫路徑時，兩者都放行。}; s{(不當成空字串；空字串算已設定。)$}{$1主機部分的變數是空字串時，`deniedMcpServers` 的規則比對該 scheme 的所有主機。}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-2-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-2-swe-ommd diff --stat docs/usage.md`，應為 4 行修改（2 新增、2 刪除）。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 6：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-2-swe-ommd status --short`（應為 5 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-2-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-2-swe-ommd commit -m 'SA-316: 白名單網址比對不忽略結尾斜線與查詢字串（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-2-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-2-swe-ommd show --stat HEAD`（應為 5 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-316-2-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit 578dcdc4dfe809bb4ad8a530aae1c0ef630249f9

第 4 項原始輸出：
`git status --short`：無輸出（乾淨）
`git show --stat HEAD`：
commit 578dcdc4dfe809bb4ad8a530aae1c0ef630249f9
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 09:55:23 2026 +0800

    SA-316: 白名單網址比對不忽略結尾斜線與查詢字串（試跑）

    docs/usage.md                                      |  4 +--
    .../denied_mcp/allowed.rs                        |  4 +--
    .../denied_mcp/allowed/tests.rs                  |  9 +++++++
    .../denied_mcp/url_match.rs                      | 30 ++++++++++++++++++++--
    .../denied_mcp/url_match/tests.rs                | 26 +++++++++++++++++++
    5 files changed, 67 insertions(+), 6 deletions(-)

測試：未跑測試
