# SA-316-3（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-316（Medium）第三步：白名單 `serverUrl` 的變數值改為依所在位置檢查（REQ-295 FR-295-06）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-3-swe-ommd`（分支 `SA-316-3-swe-ommd`，已建好）。

## 需求
- 環境提供的值只能填滿所在的網址分段；含 `*`、`#`、`?` 或跨越分段時，該項目無效。
- 主機名稱或 `[IPv6]` 加 port 有效；IPv4 加 port 放在同一個變數時無效。
- `:-` 後的預設值視同字面值，不檢查。
- 無效的項目仍算有該類項目，不退回比對 `serverName`。
- 不做：忽略項目時的 debug log、`ommd mcp add` 的檢查（FR-295-09）。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 5 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-3-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/denied_mcp/allowed/url_value.rs`
```
//! 白名單 `serverUrl` 的變數值檢查（REQ-295 FR-295-06）。
//!
//! 環境提供的值只能填滿它所在的那一段：不能新增、結束或跨越 URL 的分段，也不能帶入萬用字元。
//! 規則中的文字與 `:-` 預設值由規則作者寫，不檢查。

use crate::mcp_expand::Piece;
use url::Host;

/// 反斜線；URL 解析器把它當成斜線。
pub(super) const BACKSLASH: char = 92 as char;

/// 合併展開結果；任何一個環境值無效時為 None。
pub(super) fn join_checked(pieces: &[Piece]) -> Option<String> {
    let concat = |part: &[Piece]| part.iter().map(|p| p.text.as_str()).collect::<String>();
    let valid = |(i, p): (usize, &Piece)| !p.from_env || fits(&concat(&pieces[..i]), &p.text, &concat(&pieces[i + 1..]));
    pieces.iter().enumerate().all(valid).then(|| concat(pieces))
}

fn is_slash(c: char) -> bool {
    c == '/' || c == BACKSLASH
}

/// `value` 放在 `before` 與 `after` 之間時，是否只填滿所在的分段。
fn fits(before: &str, value: &str, after: &str) -> bool {
    if value.contains(['*', '#', '?']) || value.to_ascii_lowercase().contains("%2a") {
        return false;
    }
    let Some((_, rest)) = before.split_once("://") else { return fits_scheme(value, after) };
    if rest.contains(['?', '#']) {
        return true;
    }
    if let Some(start) = rest.find(is_slash) {
        return fits_path(&rest[start..], value, after);
    }
    let end = after.find(|c| is_slash(c) || matches!(c, '?' | '#')).unwrap_or(after.len());
    fits_authority(rest, value, &after[..end])
}

/// 後面須直接接到 `://`；整個 URL 或 scheme 加 host 放在變數時一律無效。
fn fits_scheme(value: &str, after: &str) -> bool {
    let ok = |s: &str| s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.' | '*'));
    !value.is_empty() && ok(value) && after.split_once("://").is_some_and(|(head, _)| ok(head))
}

/// `before`、`after` 只含主機與 port 的部分。
fn fits_authority(before: &str, value: &str, after: &str) -> bool {
    let bad = |c: char| is_slash(c) || c == '@' || c.is_whitespace() || c.is_control();
    if value.contains(bad) || after.contains('@') {
        return false;
    }
    let before = before.rsplit_once('@').map_or(before, |(_, host)| host);
    if let (_, Some(port)) = split_port(before) {
        return value.bytes().all(|b| b.is_ascii_digit()) && !(port.is_empty() && value.is_empty());
    }
    if value.is_empty() {
        // 只有接在完整主機之後才可以是空的，例如 `https://a.test${V}`
        return !before.is_empty() && !before.ends_with('.') && split_port(after).0.is_empty();
    }
    match split_port(value) {
        (host, Some(port)) => {
            let named = matches!(Host::parse(&format!("{before}{host}")), Ok(Host::Domain(_) | Host::Ipv6(_)));
            // IPv4 加 port 無效，照 Claude Code
            after.is_empty() && !host.is_empty() && port.parse::<u16>().is_ok() && named
        }
        (host, None) => Host::parse(&format!("{before}{host}{}", split_port(after).0)).is_ok(),
    }
}

/// 拆出主機之後的 `:<port>`；IPv6 位址內的 `:` 不算。
fn split_port(authority: &str) -> (&str, Option<&str>) {
    let from = authority.rfind(']').unwrap_or(0);
    match authority[from..].find(':') {
        Some(at) if from > 0 || !authority.starts_with('[') => (&authority[..from + at], Some(&authority[from + at + 1..])),
        _ => (authority, None),
    }
}

/// 值碰到的每一段，與前後文字合併後都不能是 `.` 或 `..`。
fn fits_path(before: &str, value: &str, after: &str) -> bool {
    let head = &before[before.rfind(is_slash).map_or(0, |i| i + 1)..];
    let tail = &after[..after.find(|c| is_slash(c) || matches!(c, '?' | '#')).unwrap_or(after.len())];
    // URL 解析器會先去除 Tab 與換行
    let touched: String = format!("{head}{value}{tail}").chars().filter(|c| !matches!(*c as u32, 9 | 10 | 13)).collect();
    touched.split(is_slash).all(|segment| !matches!(segment.to_ascii_lowercase().replace("%2e", ".").as_str(), "." | ".."))
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-3-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/mcp_expand.rs`（1 處，用 Edit）

1. 舊：
```
/// 展開 `s`；不補其他設定檔的值。變數沒有值也沒有預設值，或值不被 `accept` 接受時為 None。
/// MCP 白名單使用（REQ-295 FR-295-06）。
pub(crate) fn expand_checked(s: &str, vars: &dyn VarSource, accept: &dyn Fn(&str) -> bool) -> Option<String> {
    let mut out = String::new();
    for segment in parse(s) {
        match segment {
            Segment::Text(text) => out.push_str(text),
            Segment::Var(var) => match vars.get(var.name) {
                Some(value) if accept(&value) => out.push_str(&value),
                Some(_) => return None,
                None => out.push_str(var.default?),
            },
        }
    }
    Some(out)
}
```
新：
```
/// 展開結果的一段。
pub(crate) struct Piece {
    pub(crate) text: String,
    /// 值來自環境；規則中的文字與 `:-` 預設值為 false。
    pub(crate) from_env: bool,
}

/// 分段展開 `s`；不補其他設定檔的值。變數沒有值也沒有預設值時為 None。
/// MCP 白名單使用（REQ-295 FR-295-06）。
pub(crate) fn expand_pieces(s: &str, vars: &dyn VarSource) -> Option<Vec<Piece>> {
    let literal = |text: &str| Piece { text: text.to_string(), from_env: false };
    let one = |segment| match segment {
        Segment::Text(text) => Some(literal(text)),
        Segment::Var(var) => match vars.get(var.name) {
            Some(text) => Some(Piece { text, from_env: true }),
            None => var.default.map(literal),
        },
    };
    parse(s).into_iter().map(one).collect()
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-3-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/denied_mcp/allowed.rs`（5 處，用 Edit）

1. 舊：
```
use crate::mcp_expand::{expand_checked, ExpandedServer};
```
新：
```
use crate::mcp_expand::{expand_pieces, ExpandedServer};
```

2. 舊：
```
use serde_json::Value;

const KEY
```
新：
```
use serde_json::Value;

mod url_value;

const KEY
```

3. 舊：
```
                let pattern = expand_checked(pattern, env, &keeps_url_scope);
```
新：
```
                let pattern = expand_pieces(pattern, env).and_then(|pieces| url_value::join_checked(&pieces));
```

4. 舊：
```
                    && words.iter().zip(&command).all(|(w, c)| expand_checked(w, env, &|_| true).as_deref() == Some(*c))
```
新：
```
                    && words.iter().zip(&command).all(|(w, c)| {
                        expand_pieces(w, env).is_some_and(|pieces| pieces.iter().map(|p| p.text.as_str()).collect::<String>() == *c)
                    })
```

5. 舊：
```
/// 代入值只能是主機或路徑的一部分，不能改變 URL 的 scheme、host、path 範圍（FR-295-06）。
fn keeps_url_scope(value: &str) -> bool {
    value.chars().any(|c| c.is_ascii_alphanumeric())
        && value.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}
```
新：整行刪除，不留空行。

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-3-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/denied_mcp/allowed/tests.rs`（1 處，用 Edit）

1. 舊：
```
/// AC-295-09。
```
新：
```
/// 規則的 `V` 為 `value`（None 為未設）時，是否放行 `url`。
fn allows(rule: &str, value: Option<&str>, url: &str) -> bool {
    let rule = rule.replace("${V", "${SA316_V");
    let env = value.map_or(json!({}), |v| json!({"SA316_V": v}));
    let layers = [layer("managed", json!({"env": env, "allowedMcpServers": [{"serverUrl": rule}]}))];
    permits(&layers, true, "x", &http(url))
}

/// AC-295-11。無效的值另以字面值確認規則本身比對得到。
#[test]
fn values_may_only_fill_their_own_url_part() {
    for (rule, value, url) in [
        ("http://${V}/*", "localhost:8080", "http://localhost:8080/z"),
        ("http://${V}/*", "[::1]:8080", "http://[::1]:8080/z"),
        ("http://${V}/*", "[::1]", "http://[::1]/z"),
        ("http://${V}/*", "127.0.0.1", "http://127.0.0.1/z"),
        ("http://${V}:8080/*", "127.0.0.1", "http://127.0.0.1:8080/z"),
        ("https://${V}/*", "a.test", "https://a.test/mcp"),
        ("https://${V}/*", "A.TEST", "https://a.test/mcp"),
        ("https://${V}.test/*", "z.a", "https://z.a.test/mcp"),
        ("https://*.${V}/*", "a.test:8443", "https://z.a.test:8443/mcp"),
        ("http://127.0.0.1:${V}/*", "8080", "http://127.0.0.1:8080/z"),
        ("https://a.test/x/${V}", "y/z", "https://a.test/x/y/z"),
        ("https://a.test/x/${V}", "y:1@b", "https://a.test/x/y:1@b"),
        ("https://a.test/x?k=${V}", "a/b:c@d", "https://a.test/x?k=a/b:c@d"),
        ("https://a.test${V}", "", "https://a.test/mcp"),
        ("${V}://a.test/*", "https", "https://a.test/mcp"),
    ] {
        assert!(allows(rule, Some(value), url), "{rule} V={value} {url}");
    }
    for (rule, value, url) in [
        ("http://${V}/*", "127.0.0.1:8080", "http://127.0.0.1:8080/z"),
        ("https://${V}/*", "*", "https://a.test/mcp"),
        ("https://${V}/*", "*.test", "https://a.test/mcp"),
        ("https://${V}/*", "u@a.test", "https://a.test/mcp"),
        ("https://${V}/*", "a.test/x", "https://a.test/x/mcp"),
        ("http://127.0.0.1:${V}/*", "*", "http://127.0.0.1:8080/z"),
        ("http://127.0.0.1:${V}/*", "8080/z", "http://127.0.0.1:8080/z/y"),
        ("https://a.test/x/${V}", "../mcp", "https://a.test/mcp"),
        ("https://a.test/x/${V}", "*", "https://a.test/x/y"),
        ("https://a.test/x/${V}", "y?k=1", "https://a.test/x/y?k=1"),
        ("https://a.test/x/.${V}", "./mcp", "https://a.test/mcp"),
        ("https://a.test${V}", "/mcp", "https://a.test/mcp"),
        ("https://a.test${V}", ":8443", "https://a.test:8443/mcp"),
        ("${V}://a.test/*", "*", "https://a.test/mcp"),
        ("${V}", "https://a.test/mcp", "https://a.test/mcp"),
        ("${V}/*", "https://a.test", "https://a.test/mcp"),
    ] {
        assert!(!allows(rule, Some(value), url), "{rule} V={value} {url}");
        assert!(allows(&rule.replace("${V}", value), None, url), "字面值：{rule} V={value} {url}");
    }
}

/// AC-295-11：字面值不一定比對得到、但值本身須判為無效的寫法。
#[test]
fn unusual_values_are_rejected() {
    let newline = format!("a.test{}", 10 as char);
    let back = format!("..{}mcp", url_value::BACKSLASH);
    for (rule, value, url) in [
        ("https://${V}/*", "", "https://a.test/mcp"),
        ("https://${V}/*", "a.test#", "https://a.test/mcp"),
        ("https://${V}/*", newline.as_str(), "https://a.test/mcp"),
        ("https://a.test/x/${V}", back.as_str(), "https://a.test/mcp"),
        ("https://a.test/x/${V}", ".%2e/mcp", "https://a.test/mcp"),
        ("https://a.test/x/${V}", "y#k", "https://a.test/x/y"),
    ] {
        assert!(!allows(rule, Some(value), url), "{rule} V={value} {url}");
    }
    let default = "https://${V:-*.test}/*";
    assert!(allows(default, None, "https://a.test/mcp"), "預設值視同字面值");
    assert!(!allows(default, Some("*.test"), "https://a.test/mcp"));
    assert!(allows("${V:-https://a.test}/*", None, "https://a.test/mcp"));
}

/// AC-295-12：無效的項目仍算有該類項目，不退回名稱。
#[test]
fn invalid_entries_do_not_fall_back_to_names() {
    let (h, c) = (http("https://a.test/mcp"), server(None, &["sh", "a.sh"]));
    for value in [Some("*"), Some(""), None] {
        let env = value.map_or(json!({}), |v| json!({"SA316_V": v}));
        let mut rules = vec![json!({"serverUrl": "https://${SA316_V}/*"}), json!({"serverName": "h"}), json!({"serverName": "c"})];
        let check = |rules: &[Value]| {
            let layers = [layer("managed", json!({"env": env, "allowedMcpServers": rules}))];
            (permits(&layers, true, "h", &h), permits(&layers, true, "c", &c))
        };
        assert_eq!(check(&rules), (false, true), "{value:?}");
        rules.push(json!({"serverUrl": "https://a.test/*"}));
        assert_eq!(check(&rules), (true, true), "{value:?}");
    }
    let rules = user(json!([{"serverCommand": ["sh", "${SA316_UNSET_N}"]}, {"serverName": "h"}, {"serverName": "c"}]));
    assert!(!permits(&rules, true, "c", &c) && permits(&rules, true, "h", &h));
}

/// AC-295-09。
```

## 步驟 5：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's{^- 變數只採用 managed.*}{q{- 變數只採用 managed 設定的 `env`、啟動時的環境變數與預設值；都沒有值時，該項目無效。`serverUrl` 的變數值只能填滿所在的那一段：含 `*`、`#`、`?`，或跨越主機、port、路徑等分段時，該項目無效。無效的項目仍算有該類項目，不會改看 `serverName`。IPv4 位址加 port 不能放在同一個變數，請把 port 寫在規則裡，例如 `http://${HOST}:8080/*`。預設值視同直接寫在規則中，不受此限。}}e' /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-3-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-3-swe-ommd diff --stat docs/usage.md`，應為 2 行修改（1 新增、1 刪除）。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 6：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-3-swe-ommd status --short`（應為 4 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-3-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-3-swe-ommd commit -m 'SA-316: 白名單網址的變數值依位置檢查（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-3-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-3-swe-ommd show --stat HEAD`（應為 5 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-316-3-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit 465cedbca050b73a5c34986a33173f32094a80c3；status --short 無輸出；show --stat HEAD 5 個檔；未跑測試。
