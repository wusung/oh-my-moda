# D-188 → swe-ommd（試跑，只做第一部分）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-23
**Task:** D-188（defect，Medium）：`Interrupt` hook 的 payload 與 `matcher` 改成與 Claude Code 相同。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-188-swe-ommd`（分支 `D-188-swe-ommd`，已建好）。下文以 `W` 代表這個路徑；實際執行時一律寫完整路徑。

## 需求（REQ-109）
- FR-109-03～06：`source` 是字串 `user`／`session`／`system`；`reason`、`via`、`ommd_source_session`、`ommd_reason` 是同一層的欄位。要求方不明時 `source` 為 `user`。
- FR-109-09：`matcher` 比對 `source`。只含英數字、`_`、`-`、空白、`,`、`|` 時是完整比對的清單，否則是不錨定的正規表示式。
- **本單不做**：結束中不執行 hook（FR-109-10）、權限提示的 `permission_denied`、FR-109-07 的輸出改寫入 debug log、FR-109-13、FR-109-14 的 `person` 警告。`InterruptSource` 的定義不變。

## 規則
- 所有指令用 Bash tool 實際執行；改既有檔先 Read 再 Edit；路徑一律用絕對路徑。
- Edit 只改寫明的行，不要改動相鄰行。程式碼照下文逐字抄，引號前的反斜線只照下文，不要另外加。
- **`docs/usage.md` 很大，Read 必須帶 `offset` 與 `limit`，不可讀整份**，否則 context 會用盡。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 7 個檔案。

## 步驟 1：`W/oh-my-moda/crates/oh-my-moda-hooks/src/interrupt.rs`（4 處）
1. 檔頭這 2 行：
```rust
//! - `source`: `{"type":"person","channel":?}` / `{"type":"session","source_session":...}` /
//!   `{"type":"system","reason":...}`
```
   換成：
```rust
//! - `source`: `user`／`session`／`system`；`reason`、`via`、`ommd_source_session`、`ommd_reason`
//!   見 [`InterruptSource::to_json_value`]
```
2. 整個 `impl InterruptSource { … }` 區塊（從 `impl InterruptSource {` 到它結尾的 `}`）換成：
```rust
impl InterruptSource {
    /// payload 的 `source`，也是 `matcher` 比對的值（FR-109-03、09）。要求方不明時視為使用者。
    pub fn kind(&self) -> &'static str {
        match self {
            InterruptSource::Person { .. } => "user",
            InterruptSource::Session { source_session } if ["", "unknown"].contains(&source_session.as_str()) => "user",
            InterruptSource::Session { .. } => "session",
            InterruptSource::System { .. } => "system",
        }
    }

    /// payload 中說明來源的欄位（FR-109-04～06）。
    pub fn to_json_value(&self) -> Value {
        let mut fields = json!({"source": self.kind(), "reason": "stop"});
        match self {
            InterruptSource::Person { .. } => fields["via"] = json!("terminal"),
            InterruptSource::Session { source_session } if self.kind() == "session" => {
                fields["ommd_source_session"] = json!(source_session);
            }
            InterruptSource::Session { .. } => {}
            InterruptSource::System { reason } => {
                fields["reason"] = json!("other");
                if reason == "timeout" {
                    fields["ommd_reason"] = json!("timeout");
                }
            }
        }
        fields
    }
}

/// `matcher` 是否符合 `source`（FR-109-09）：只含英數字、`_`、`-`、空白、`,`、`|` 時是完整比對的清單，
/// 否則是不錨定的正規表示式。
pub(crate) fn source_matches(matcher: &str, source: &str) -> bool {
    let matcher = matcher.trim();
    let listed = |c: char| c.is_ascii_alphanumeric() || "_- ,|".contains(c);
    if !matcher.is_empty() && matcher.chars().all(listed) {
        return matcher.split([',', '|']).any(|value| value.trim() == source);
    }
    super::hook::matcher_matches(matcher, source)
}
```
3. 這 6 行：
```rust
        let mut context = json!({
            "hook_event_name": "Interrupt",
            "session_id": session_id,
            "cwd": cwd,
            "source": source.to_json_value(),
        });
```
   換成：
```rust
        let mut context = source.to_json_value();
        context["hook_event_name"] = json!("Interrupt");
        context["session_id"] = json!(session_id);
        context["cwd"] = json!(cwd);
```
4. `        for hook in self.matching_hooks("Interrupt", "") {` 換成：
```rust
        for hook in self.matching_hooks("Interrupt", source.kind()) {
```

## 步驟 2：`W/oh-my-moda/crates/oh-my-moda-hooks/src/hook.rs`（4 處）
1. 檔頭這 2 行：
```rust
//! reported on stderr and the group matches nothing. Matchers only apply to
//! `PreToolUse`; `Stop` hooks always run.
```
   換成：
```rust
//! reported on stderr and the group matches nothing. For `Interrupt` the matcher is
//! compared with `source`, see `interrupt.rs`; `Stop` hooks always run.
```
2. `    /// HTTP hooks; for `PreToolUse` the group's matcher is applied to `tool_name`.` 換成：
```rust
    /// HTTP hooks. The group's matcher is applied to `tool_name`; for `Interrupt` that is the source.
```
3. 這 3 行：
```rust
            if event == "PreToolUse" && !matcher_matches(&group.matcher, tool_name) {
                continue;
            }
```
   換成：
```rust
            let matched = match event {
                "PreToolUse" => matcher_matches(&group.matcher, tool_name),
                "Interrupt" => crate::interrupt::source_matches(&group.matcher, tool_name),
                _ => true,
            };
            if !matched {
                continue;
            }
```
4. `fn matcher_matches(matcher: &str, tool_name: &str) -> bool {` 換成：
```rust
pub(crate) fn matcher_matches(matcher: &str, tool_name: &str) -> bool {
```

## 步驟 3：`W/oh-my-moda/crates/oh-my-moda-hooks/src/interrupt/tests.rs`（4 處）
1. 這 2 行：
```rust
    assert_eq!(payload["source"]["type"], "person");
    assert_eq!(payload["source"]["channel"], "keyboard");
```
   換成：
```rust
    assert_eq!(payload["source"], "user");
    assert_eq!(payload["reason"], "stop");
    assert_eq!(payload["via"], "terminal");
```
2. 這 2 行：
```rust
    assert_eq!(payload["source"]["type"], "session");
    assert_eq!(payload["source"]["source_session"], "unknown");
```
   換成：
```rust
    assert_eq!(payload["source"], "user");
    assert!(payload.get("ommd_source_session").is_none(), "{payload}");
```
3. 這 2 行：
```rust
    assert_eq!(payload["source"]["type"], "system");
    assert_eq!(payload["source"]["reason"], "resource-limit");
```
   換成：
```rust
    assert_eq!(payload["source"], "system");
    assert_eq!(payload["reason"], "other");
    assert!(payload.get("ommd_reason").is_none(), "{payload}");
```
4. 檔尾加（與前一個函式之間空一行）：
```rust
/// FR-109-04～06：各來源的欄位；不適用的欄位不輸出。
#[test]
fn payload_fields_of_each_source() {
    let session = |id: &str| InterruptSource::Session { source_session: id.into() }.to_json_value();
    let person = InterruptSource::Person { channel: Some("signal".into()) };
    assert_eq!(person.to_json_value(), serde_json::json!({"source": "user", "reason": "stop", "via": "terminal"}));
    assert_eq!(session("abc"), serde_json::json!({"source": "session", "reason": "stop", "ommd_source_session": "abc"}));
    for unknown in ["", "unknown"] {
        assert_eq!(session(unknown), serde_json::json!({"source": "user", "reason": "stop"}));
    }
    let timeout = InterruptSource::System { reason: "timeout".into() };
    let expected = serde_json::json!({"source": "system", "reason": "other", "ommd_reason": "timeout"});
    assert_eq!(timeout.to_json_value(), expected);
}

/// AC-109-07：清單為完整比對，其他寫法為正規表示式；無效的正規表示式不執行。
#[test]
fn matcher_is_compared_with_the_source() {
    for matcher in ["user", "user|system", "user, system", "^us", "*", ""] {
        assert!(super::source_matches(matcher, "user"), "{matcher}");
    }
    for matcher in ["us", "User", "session", "person", "["] {
        assert!(!super::source_matches(matcher, "user"), "{matcher}");
    }
}

/// 只執行 `matcher` 符合的 hook。
#[tokio::test]
async fn run_interrupt_applies_the_matcher() {
    for (matcher, runs) in [("user", true), ("session|system", false)] {
        let captured = temp_path("matcher");
        let mut settings = settings_with_interrupt(&format!("cat > {}", captured.display()));
        settings.hooks.hooks.get_mut("Interrupt").unwrap()[0].matcher = matcher.to_string();
        Hooks::new(settings).run_interrupt("sess-7", "/tmp", InterruptSource::Person { channel: None }, None).await;
        assert_eq!(captured.exists(), runs, "{matcher}");
        let _ = std::fs::remove_file(&captured);
    }
}
```

## 步驟 4：`W/oh-my-moda/crates/oh-my-moda-cli/tests/sa118_interrupt.rs`（8 處）
1. `//! - AC-109-01：SIGINT → source=person、channel=signal` 換成 `//! - AC-109-01：SIGINT → source=user、via=terminal`
2. `//! - AC-109-02：另一個行程 `ommd stop <id>` → source=session、source_session=要求方` 換成 `//! - AC-109-02：另一個行程 `ommd stop <id>` → source=session、ommd_source_session=要求方`
3. `//! - AC-109-03：`OMMD_TURN_TIMEOUT_SECS` → source=system、reason=timeout` 換成 `//! - AC-109-03：`OMMD_TURN_TIMEOUT_SECS` → source=system、ommd_reason=timeout`
4. 這 2 行：
```rust
    assert_eq!(p["source"]["type"], "system");
    assert_eq!(p["source"]["reason"], "timeout");
```
   換成：
```rust
    assert_eq!(p["source"], "system");
    assert_eq!(p["reason"], "other");
    assert_eq!(p["ommd_reason"], "timeout");
```
5. 這 2 行：
```rust
    assert_eq!(p["source"]["type"], "session");
    assert_eq!(p["source"]["source_session"], "requester-session");
```
   換成：
```rust
    assert_eq!(p["source"], "session");
    assert_eq!(p["ommd_source_session"], "requester-session");
```
6. `/// AC-109-01（訊號管道）：SIGINT 中斷 turn，source=person、channel=signal。` 換成 `/// AC-109-01（訊號管道）：SIGINT 中斷 turn，source=user、via=terminal。`
7. 這 2 行：
```rust
    assert_eq!(p["source"]["type"], "person");
    assert_eq!(p["source"]["channel"], "signal");
```
   換成：
```rust
    assert_eq!(p["source"], "user");
    assert_eq!(p["via"], "terminal");
```
8. `    assert_eq!(payload(&fx)["source"]["channel"], "signal");` 換成 `    assert_eq!(payload(&fx)["source"], "user");`

## 步驟 5：`W/oh-my-moda/crates/oh-my-moda-cli/src/commands/hooks.rs`（4 行）
1. `    "  {\"hook_event_name\":\"Interrupt\",` 開頭的那一行換成：
```rust
    "  {\"hook_event_name\":\"Interrupt\",\"session_id\":\"<id>\",\"cwd\":\"<dir>\",\"source\":\"user\",\"reason\":\"stop\",\"via\":\"terminal\"}",
```
2. `    "  person   Esc`、`    "  session  another`、`    "  system   turn timeout` 開頭的 3 行換成：
```rust
    "  user     Esc or Ctrl+C during a turn (via \"terminal\"), or `ommd stop <session-id>` without OMMD_SESSION_ID",
    "  session  another session runs `ommd stop <session-id>` (ommd_source_session = its OMMD_SESSION_ID)",
    "  system   turn timeout via OMMD_TURN_TIMEOUT_SECS (reason \"other\", ommd_reason \"timeout\") or SIGTERM",
    "The matcher is compared with the source, for example \"user\" or \"user|session\".",
```

## 步驟 6：`W/oh-my-moda/crates/oh-my-moda-config/src/settings/hook_events.rs`（1 處）
`payload source 為 person/session/system` 換成 `payload source 為 user/session/system`

## 步驟 7：`W/docs/usage.md`（3 處；Read 帶 `offset` 2005、`limit` 32）
1. `- Interrupt：表示會話被中斷的 hook 事件。` 開頭的那一行換成：
```
- Interrupt：表示會話被中斷的 hook 事件。v0.11.0 起（尚未出版），payload 的 `source` 是字串 `user`、`session` 或 `system`，`matcher` 比對這個值，例如 `"user|session"`（D-188）。v0.10.0 以前（含）的 `source` 是物件，種類在 `source.type`，使用者中斷時為 `person`，而且 `matcher` 無效。
```
2. 表格（從 `| 中斷方式 | source.type | 其他欄位 |` 到 `| SIGTERM |` 開頭那行，共 8 行）換成：
```
| 中斷方式（v0.11.0 起） | `source` | 其他欄位 |
|---|---|---|
| 互動模式按 Esc，或 Ctrl+C／SIGINT | `user` | `reason: "stop"`、`via: "terminal"` |
| 另一個 session 執行 `ommd stop <id>`（只適用於停止互動會話中執行的 turn） | `session` | `reason: "stop"`、`ommd_source_session`（要求方的 `OMMD_SESSION_ID`） |
| 同上，但要求方沒有 `OMMD_SESSION_ID` | `user` | `reason: "stop"` |
| 超過 `OMMD_TURN_TIMEOUT_SECS` 秒 | `system` | `reason: "other"`、`ommd_reason: "timeout"` |
| 以 `ommd stop <id>` 停止 `--bg` 背景工作，或 SIGTERM | `system` | `reason: "other"` |
```
3. 刪除這 2 行（`- ommd 的 `source` 是物件，` 開頭與 `- v0.9.0、v0.10.0 不能用 `matcher`` 開頭），改成 1 行：
```
- 新舊版本都能用的寫法：`jq -r '.source | if type == "object" then (if .type == "person" then "user" else .type end) else . end'`。
```

## 步驟 8：自查與提交
1. Bash，貼原始輸出：`git -C W diff --stat`。應為 7 個檔。
2. Bash，貼原始輸出：`grep -rnE '"source"\]\["|source=person' W/oh-my-moda/crates/oh-my-moda-hooks/src W/oh-my-moda/crates/oh-my-moda-cli/tests/sa118_interrupt.rs`。必須沒有輸出。
3. Bash：`git -C W add oh-my-moda/crates docs/usage.md`，再 `git -C W commit -m 'D-188: Interrupt hook 的 payload 與 matcher 對齊 Claude Code（試跑，第一部分）'`。
4. Bash，貼原始輸出：`git -C W status --short`（必須沒有輸出）與 `git -C W show --stat HEAD`。
5. **呼叫 Edit tool** 改本檔：old_string 為 `REPLY-PENDING`＋換行＋`END`，new_string 為 commit hash、步驟 4 的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/D-188-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是步驟 5 沒有執行，回去做。

## Reply
REPLY-PENDING
END

## 追加 1：完成步驟 7、8
步驟 1～6 已核對正確，不要再改。先前打開的是另一個檔；正確的檔案是（注意 `D-188-swe-ommd` 後面直接接 `docs`）：
`/home/ubuntu/Workspace/oh-my-moda-wt/D-188-swe-ommd/docs/usage.md`

1. Read 上面這個檔，帶 `offset` 2005、`limit` 32。
2. 照本檔「步驟 7」的 3 處，用 Edit 改上面這個檔。
3. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-188-swe-ommd diff docs/usage.md`
4. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-188-swe-ommd add oh-my-moda/crates docs/usage.md`
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-188-swe-ommd commit -m 'D-188: Interrupt hook 的 payload 與 matcher 對齊 Claude Code（試跑，第一部分）'`
6. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-188-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-188-swe-ommd show --stat HEAD`（應為 7 個檔）。
7. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING-FIX1` 換成 commit hash、第 6 項的原始輸出與「未跑測試」。
8. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/D-188-swe-ommd.md`

REPLY-PENDING-FIX1

## 追加 2：完成 usage 與提交（取代追加 1）
步驟 1～6 已完成（6 個檔未提交，屬正常），不要再改。**不要用 Read tool 讀 `docs/usage.md`**：目前版本的 Read 會忽略 `offset`、`limit`，一律回傳整份。

1. Bash，看要改的段落：`sed -n '2009p;2015,2022p;2028,2031p' /home/ubuntu/Workspace/oh-my-moda-wt/D-188-swe-ommd/docs/usage.md`
2. Bash，看新內容：`grep -n -A 26 '^## 步驟 7' /home/ubuntu/Workspace/oh-my-moda/handoff/D-188-swe-ommd.md`
3. 用 Edit 改 `/home/ubuntu/Workspace/oh-my-moda-wt/D-188-swe-ommd/docs/usage.md` 的 3 處：第 2009 行、第 2015～2022 行的表格、第 2030～2031 行（2 行改成 1 行）。old_string 從第 1 項的輸出逐字複製，new_string 從第 2 項的輸出逐字複製。
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-188-swe-ommd diff docs/usage.md`
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-188-swe-ommd add oh-my-moda/crates docs/usage.md`
6. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-188-swe-ommd commit -m 'D-188: Interrupt hook 的 payload 與 matcher 對齊 Claude Code（試跑，第一部分）'`
7. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-188-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-188-swe-ommd show --stat HEAD`（應為 7 個檔）。
8. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING-FIX2` 換成 commit hash、第 7 項的原始輸出與「未跑測試」。
9. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/D-188-swe-ommd.md`

commit 6a0774aaf37de6e226afbedd795fe82d1cdba5e1
Author: wusung <twkoci@gmail.com>
Date:   Wed Dec 23 23:25:25 2026 +0800

    D-188: Interrupt hook 的 payload 與 matcher 對齊 Claude Code（試跑，第一部分）

 docs/usage.md                                      | 18 ++++---
 .../crates/oh-my-moda-cli/src/commands/hooks.rs    | 9 ++--
 .../crates/oh-my-moda-cli/tests/sa118_interrupt.rs | 23 ++++-----
 .../oh-my-moda-config/src/settings/hook_events.rs  | 2 +-
 oh-my-moda/crates/oh-my-moda-hooks/src/hook.rs     | 15 ++++--
 .../crates/oh-my-moda-hooks/src/interrupt.rs       | 55 +++++++++++++++-------
 .../crates/oh-my-moda-hooks/src/interrupt/tests.rs | 53 ++++++++++++++++++---
 7 files changed, 122 insertions(+), 53 deletions(-)
未跑測試

## 退回修正 1
usage 有 2 行開頭多了一個 `-`。用 Bash 依序執行，每項貼原始輸出：
1. `perl -pi -e 's/^-- (Interrupt：|新舊版本)/- $1/' /home/ubuntu/Workspace/oh-my-moda-wt/D-188-swe-ommd/docs/usage.md`
2. `grep -cE '^-- ' /home/ubuntu/Workspace/oh-my-moda-wt/D-188-swe-ommd/docs/usage.md`（必須是 0）
3. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-188-swe-ommd diff --stat`（1 個檔、2 行）
4. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-188-swe-ommd commit -am 'D-188: 修正 usage 清單符號（試跑）'`
5. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-188-swe-ommd status --short`（必須沒有輸出）
