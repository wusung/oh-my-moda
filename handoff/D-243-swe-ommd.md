# D-243（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** D-243（High）的第一步：狀態列的上下文用量改為最近一次回應的用量（REQ-076 FR-076-08）；不含快取 token。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-243-swe-ommd`（分支 `D-243-swe-ommd`，已建好）。

## 需求
- `context_window` 以最近一次回應計算，不逐輪相加；花費維持整個會話的累計。
- 百分比以自動壓縮視窗為分母，自動壓縮關閉時以 `context_window_size` 為分母。
- 第一次回應前，兩個 total 為 0，百分比與 `current_usage` 為 `null`。
- `exceeds_200k_tokens` 以同一次回應的輸入與輸出總和判斷。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 6 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-243-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/statusline/payload/tests.rs`
```
//! D-243（REQ-076 FR-076-08）：上下文用量只看最近一次回應。

use super::*;
use oh_my_moda_model::traits::Usage;

fn user(text: &str) -> HistoryEntry {
    HistoryEntry::User { text: text.into() }
}

fn reply(usage: Option<(u64, u64)>) -> HistoryEntry {
    let usage = usage.map(|(input_tokens, output_tokens)| Usage { input_tokens, output_tokens, stop_reason: None });
    HistoryEntry::Assistant { text: "x".repeat(40), usage, tool_calls: Vec::new(), thinking: Vec::new() }
}

fn payload(entries: &[HistoryEntry], compact_window: Option<u64>) -> Value {
    let info = SessionInfo {
        session_id: None,
        session_name: None,
        transcript_path: None,
        version: "0".into(),
        project_dir: "/p".into(),
        started: Instant::now(),
    };
    let mut snap = Snapshot { context_window_size: 400_000, compact_window, ..Default::default() };
    snap.count_history(entries);
    build_payload(&info, &snap, &ModelPricing::default())
}

#[test]
fn rounds_are_not_added_up() {
    let round = [user("hi"), reply(Some((90_000, 20)))];
    let v = payload(&[round.clone(), round.clone(), round].concat(), None);
    let context = &v["context_window"];
    assert_eq!(context["total_input_tokens"], 90_000);
    assert_eq!(context["total_output_tokens"], 20);
    assert_eq!(context["current_usage"]["input_tokens"], 90_000);
    assert_eq!(v["exceeds_200k_tokens"], false);
}

#[test]
fn one_large_reply_exceeds_200k() {
    assert_eq!(payload(&[user("hi"), reply(Some((200_000, 0)))], None)["exceeds_200k_tokens"], false);
    assert_eq!(payload(&[user("hi"), reply(Some((200_000, 1)))], None)["exceeds_200k_tokens"], true);
}

#[test]
fn percentage_uses_the_compact_window_when_set() {
    let entries = [user("hi"), reply(Some((100_000, 20)))];
    for (window, used) in [(Some(200_000), 50), (None, 25)] {
        let v = payload(&entries, window);
        assert_eq!(v["context_window"]["used_percentage"], used);
        assert_eq!(v["context_window"]["remaining_percentage"], 100 - used);
        assert_eq!(v["context_window"]["context_window_size"], 400_000);
    }
}

#[test]
fn before_the_first_reply_usage_is_null() {
    let v = payload(&[user("hi")], None);
    let context = &v["context_window"];
    assert_eq!(context["total_input_tokens"], 0);
    assert_eq!(context["total_output_tokens"], 0);
    for key in ["used_percentage", "remaining_percentage", "current_usage"] {
        assert!(context[key].is_null(), "{key} {v}");
    }
}

/// 端點沒有回報用量時，以這次回應之前的全部對話估算輸入。
#[test]
fn missing_usage_is_estimated() {
    let first = [user(&"x".repeat(400)), reply(None)];
    let before = payload(&first, None)["context_window"]["total_input_tokens"].as_u64().unwrap();
    assert!(before > 0);
    let both = payload(&[first.clone(), first].concat(), None);
    assert!(both["context_window"]["total_input_tokens"].as_u64().unwrap() > 2 * before);
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/D-243-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/statusline/payload.rs`（9 處，用 Edit）

1. 舊：
```
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub context_window_size: u64,
    pub has_messages: bool,
```
新：
```
    /// 整個會話的累計，只用來計算花費。
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub context_window_size: u64,
    /// 自動壓縮視窗（token）；關閉時為 `None`。
    pub compact_window: Option<u64>,
    /// 最近一次回應的用量；第一次回應前為 `None`（D-243）。
    pub last_reply: Option<ReplyUsage>,
```

2. 舊：
```
/// 會話中會變動的狀態（每次觸發時取樣）。
```
新：
```
/// 一次模型回應的用量。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReplyUsage {
    pub input: u64,
    pub output: u64,
}

/// 會話中會變動的狀態（每次觸發時取樣）。
```

3. 舊：
```
        for e in entries {
            match e {
```
新：
```
        let mut conversation = 0; // 到目前為止整段對話的估算值
        for e in entries {
            if let HistoryEntry::Assistant { usage, .. } = e {
                self.last_reply = Some(match usage {
                    Some(u) => ReplyUsage { input: u.input_tokens, output: u.output_tokens },
                    None => ReplyUsage { input: conversation, output: entry_tokens(e) },
                });
            }
            conversation += entry_tokens(e);
            match e {
```

4. 舊：
```
        self.has_messages = !entries.is_empty();
```
新：整行刪除，不留空行。

5. 舊：
```
    let used = snap.input_tokens + snap.output_tokens;
    let size = snap.context_window_size.max(1);
    let used_pct = ((used as f64 / size as f64) * 100.0).round().min(100.0) as u64;
```
新：
```
    let reply = snap.last_reply.unwrap_or_default();
    let size = snap.compact_window.unwrap_or(snap.context_window_size).max(1);
    let used_pct = snap.last_reply.map(|r| ((r.input as f64 / size as f64) * 100.0).round().min(100.0) as u64);
```

6. 舊：
```
    let current_usage = if snap.has_messages {
        json!({
            "input_tokens": snap.input_tokens,
            "output_tokens": snap.output_tokens,
            "cache_creation_input_tokens": 0,
            "cache_read_input_tokens": 0,
        })
    } else {
        Value::Null
    };
```
新：
```
    let current_usage = snap.last_reply.map(|r| {
        json!({
            "input_tokens": r.input,
            "output_tokens": r.output,
            "cache_creation_input_tokens": 0,
            "cache_read_input_tokens": 0,
        })
    });
```

7. 舊：
```
            "total_input_tokens": snap.input_tokens,
            "total_output_tokens": snap.output_tokens,
```
新：
```
            "total_input_tokens": reply.input,
            "total_output_tokens": reply.output,
```

8. 舊：
```
            "remaining_percentage": 100 - used_pct,
```
新：
```
            "remaining_percentage": used_pct.map(|used| 100 - used),
```

9. 舊：
```
        "exceeds_200k_tokens": used > 200_000,
    })
}
```
新：
```
        "exceeds_200k_tokens": reply.input + reply.output > 200_000,
    })
}

#[cfg(test)]
mod tests;
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/D-243-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/statusline.rs`（1 處，用 Edit）

1. 舊：
```
    let mut snap = payload::Snapshot {
```
新：
```
    let autocompact = oh_my_moda_agent::autocompact::parse_autocompact(&agent.settings.context.autocompact);
    let mut snap = payload::Snapshot {
        compact_window: autocompact.threshold(context_window_size),
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/D-243-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/statusline/tests.rs`（2 處，用 Edit）

1. 舊：
```
    snap.count_history(&[HistoryEntry::User { text: "x".repeat(400) }]);
```
新：
```
    let reply = HistoryEntry::Assistant { text: "ok".into(), usage: None, tool_calls: Vec::new(), thinking: Vec::new() };
    snap.count_history(&[HistoryEntry::User { text: "x".repeat(400) }, reply]);
```

2. 舊：
```
    assert_eq!(v["context_window"]["used_percentage"], 0);
```
新：
```
    assert_eq!(v["context_window"]["total_input_tokens"], 0);
    assert!(v["context_window"]["used_percentage"].is_null());
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/D-243-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa096_statusline.rs`（1 處，用 Edit）

1. 舊：
```
    assert!(v["context_window"]["used_percentage"].is_number(), "{v}");
```
新：
```
    assert!(v["context_window"]["used_percentage"].is_null(), "第一次回應前沒有用量：{v}");
    assert!(v["context_window"]["context_window_size"].is_number(), "{v}");
```

## 步驟 6：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 'BEGIN{$n=chr(10)} s{^- [*][*]上下文用量不準確，不要依百分比判斷是否該壓縮（D-243，尚無修正版）。[*][*] }{- 上下文用量（D-243）：v0.11.0 起（尚未出版）以最近一次回應的用量計算，百分比以自動壓縮視窗為分母，自動壓縮關閉時以 `context_window_size` 為分母。第一次回應前，百分比與 `current_usage` 是 `null`，腳本請自行處理。快取 token 尚未計入。$n- **更早的版本用量不準確，不要依百分比判斷是否該壓縮。** }' /home/ubuntu/Workspace/oh-my-moda-wt/D-243-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-243-swe-ommd diff --stat docs/usage.md`，應為 3 行修改（2 新增、1 刪除）。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 7：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-243-swe-ommd status --short`（應為 5 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-243-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-243-swe-ommd commit -m 'D-243: 狀態列的上下文用量改為最近一次回應（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-243-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-243-swe-ommd show --stat HEAD`（應為 6 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/D-243-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit 2b8d05c4708b2ebfe10f2b6e92afbce6c4bb7f61；第 4 項原始輸出：`git status --short` 無輸出（已乾淨），`show --stat HEAD` 為 6 個檔。未跑測試。
