# SA-316-5（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-316（Medium）第五步：白名單項目因變數而無效時，寫入 debug log（REQ-295 FR-295-06）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-5-swe-ommd`（分支 `SA-316-5-swe-ommd`，已建好）。

## 需求
- 記錄項目的層級與索引、變數名稱與原因。
- 不記錄變數值。
- 比對結果不變。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 5 個檔案。

## 步驟 1：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-5-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/mcp_expand.rs`（6 處，用 Edit）

1. 舊：
```
    pub(crate) text: String,
    /// 值來自環境；規則中的文字與 `:-` 預設值為 false。
    pub(crate) from_env: bool,
}
```
新：
```
    pub(crate) text: String,
    /// 值來自環境時為變數名稱；規則中的文字與 `:-` 預設值為 None。
    pub(crate) env_name: Option<String>,
}
```

2. 舊：
```
變數沒有值也沒有預設值時為 None。
```
新：
```
變數沒有值也沒有預設值時，錯誤為變數名稱。
```

3. 舊：
```
vars: &dyn VarSource) -> Option<Vec<Piece>> {
```
新：
```
vars: &dyn VarSource) -> Result<Vec<Piece>, String> {
```

4. 舊：
```
text: text.to_string(), from_env: false }
```
新：
```
text: text.to_string(), env_name: None }
```

5. 舊：
```
        Segment::Text(text) => Some(literal(text)),
```
新：
```
        Segment::Text(text) => Ok(literal(text)),
```

6. 舊：
```
            Some(text) => Some(Piece { text, from_env: true }),
            None => var.default.map(literal),
```
新：
```
            Some(text) => Ok(Piece { text, env_name: Some(var.name.to_string()) }),
            None => var.default.map(literal).ok_or_else(|| var.name.to_string()),
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-5-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/denied_mcp/allowed/url_value.rs`（2 處，用 Edit）

1. 舊：
```
/// 合併展開結果；任何一個環境值無效時為 None。
pub(super) fn join_checked(pieces: &[Piece]) -> Option<String> {
```
新：
```
/// 合併展開結果；任何一個環境值無效時，錯誤為第一個無效的變數名稱。
pub(super) fn join_checked(pieces: &[Piece]) -> Result<String, String> {
```

2. 舊：
```
    let valid = |(i, p): (usize, &Piece)| !p.from_env || fits(&concat(&pieces[..i]), &p.text, &concat(&pieces[i + 1..]));
    pieces.iter().enumerate().all(valid).then(|| concat(pieces))
```
新：
```
    for (i, piece) in pieces.iter().enumerate() {
        let Some(name) = &piece.env_name else { continue };
        if !fits(&concat(&pieces[..i]), &piece.text, &concat(&pieces[i + 1..])) {
            return Err(name.clone());
        }
    }
    Ok(concat(pieces))
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-5-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/denied_mcp/allowed.rs`（9 處，用 Edit）

1. 舊：
```
/// 有效來源的白名單聯集；
```
新：
```
/// 一個白名單項目與它的位置。
#[derive(Debug, Clone, PartialEq, Eq)]
struct AllowRule {
    /// 例如 `managed settings: allowedMcpServers[0]`。
    at: String,
    rule: DeniedMcpRule,
}

/// 有效來源的白名單聯集；
```

2. 舊：
```
    rules: Option<Vec<DeniedMcpRule>>,
```
新：
```
    rules: Option<Vec<AllowRule>>,
```

3. 舊：
```
let mut rules: Option<Vec<DeniedMcpRule>> = None;
```
新：
```
let mut rules: Option<Vec<AllowRule>> = None;
```

4. 舊：
```
        let mut typed = rules
            .iter()
```
新：
```
        let mut typed = rules
            .iter()
            .map(|r| &r.rule)
```

5. 舊：
```
rules.iter().any(|r| matches!(r, DeniedMcpRule::Name(n) if n == name))
```
新：
```
rules.iter().any(|r| matches!(&r.rule, DeniedMcpRule::Name(n) if n == name))
```

6. 舊：
```
                pattern.zip(url.as_ref()).is_some_and(
```
新：
```
                pattern.ok().zip(url.as_ref()).is_some_and(
```

7. 舊：
```
expand_pieces(w, env).is_some_and(|pieces|
```
新：
```
expand_pieces(w, env).is_ok_and(|pieces|
```

8. 舊：
```
fn parse_list(source: &SettingsLayer, list: &Value) -> Result<Vec<DeniedMcpRule>> {
```
新：
```
impl AllowedMcpServers {
    /// 在 debug log 記錄因變數而無效的項目；不記錄變數值（FR-295-06）。
    pub(super) fn log_ignored(&self, env: &PolicyEnv) {
        for entry in self.rules.iter().flatten() {
            if let Some(problem) = problem(&entry.rule, env) {
                crate::debug::log("mcp", format!("{} matches no server: {problem}", entry.at));
            }
        }
    }
}

/// 項目因變數而無效的原因；只含變數名稱。
fn problem(rule: &DeniedMcpRule, env: &PolicyEnv) -> Option<String> {
    let unset = |name: String| format!("variable {name} is not set");
    match rule {
        DeniedMcpRule::Name(_) => None,
        DeniedMcpRule::Command(words) => words.iter().find_map(|w| expand_pieces(w, env).err()).map(unset),
        DeniedMcpRule::Url(pattern) => match expand_pieces(pattern, env) {
            Err(name) => Some(unset(name)),
            Ok(pieces) => url_value::join_checked(&pieces)
                .err()
                .map(|name| format!("the value of variable {name} does not fit its part of the URL")),
        },
    }
}

fn parse_list(source: &SettingsLayer, list: &Value) -> Result<Vec<AllowRule>> {
```

9. 舊：
```
        rules.push(rule);
```
新：
```
        rules.push(AllowRule { at: format!("{layer} settings: {KEY}[{idx}]"), rule });
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-5-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/denied_mcp.rs`（1 處，用 Edit）

1. 舊：
```
        Ok(Self { broken: files.broken, allowed, ..Self::from_layers(&files.layers)? })
```
新：
```
        let policy = Self { broken: files.broken, allowed, ..Self::from_layers(&files.layers)? };
        policy.allowed.log_ignored(&policy.env);
        Ok(policy)
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-5-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/denied_mcp/allowed/tests.rs`（1 處，用 Edit）

1. 舊：
```
/// AC-295-09。
```
新：
```
/// FR-295-06：記錄的原因含變數名稱，不含變數值。
#[test]
fn ignored_entries_report_the_variable_but_not_its_value() {
    let mut env = PolicyEnv::default();
    env.add_layer("managed", &json!({"env": {"SA316_BAD": "secret.test/x", "SA316_OK": "a.test"}}));
    let url = |s: &str| problem(&DeniedMcpRule::Url(s.to_string()), &env);
    let bad = url("https://${SA316_BAD}/*").unwrap();
    assert!(bad.contains("SA316_BAD") && !bad.contains("secret"), "{bad}");
    assert!(url("https://${SA316_UNSET_HOST}/*").unwrap().contains("SA316_UNSET_HOST is not set"));
    assert_eq!(url("https://${SA316_OK}/*"), None);
    let command = |s: &str| problem(&DeniedMcpRule::Command(vec!["sh".to_string(), s.to_string()]), &env);
    assert!(command("${SA316_UNSET_N}").unwrap().contains("SA316_UNSET_N is not set"));
    assert_eq!(command("${SA316_BAD}"), None, "命令的值沒有限制");
    let list = AllowedMcpServers::from_layers(&user(json!([{"serverName": "a"}, {"serverUrl": "https://a.test"}])), true).unwrap();
    assert_eq!(list.rules.unwrap()[1].at, "user settings: allowedMcpServers[1]");
}

/// AC-295-09。
```

## 步驟 6：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-5-swe-ommd status --short`（應為 5 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-5-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-5-swe-ommd commit -m 'SA-316: 記錄因變數而無效的白名單項目（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-5-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-5-swe-ommd show --stat HEAD`（應為 5 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-316-5-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit b5918721b2d29b41e641ddcc7185d0eef08a64bb

第 4 項原始輸出（git status --short：無輸出；git show --stat HEAD）：

commit b5918721b2d29b41e641ddcc7185d0eef08a64bb
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 10:51:32 2026 +0800

    SA-316: 記錄因變數而無效的白名單項目（試跑）

 .../crates/oh-my-moda-config/src/denied_mcp.rs     |  4 +-
 .../oh-my-moda-config/src/denied_mcp/allowed.rs    | 49 ++++++++++++++++++----
 .../src/denied_mcp/allowed/tests.rs                | 17 ++++++
 .../src/denied_mcp/allowed/url_value.rs            | 13 ++++--
 .../crates/oh-my-moda-config/src/mcp_expand.rs     | 16 +++----
 5 files changed, 79 insertions(+), 20 deletions(-)

測試狀態：未跑測試
