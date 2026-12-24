# D-247（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** D-247（defect，Low）：互動會話期間的警告改經 `terminal_output::print` 印出，不疊在即時回覆上。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd`（分支 `D-247-swe-ommd`，已建好）。

## 需求
- `oh-my-moda-agent` 中，會話期間可能印出的 `eprintln!` 外層加上 `oh_my_moda_config::terminal_output::print(|| …)`；訊息文字不變。
- 原本印完再呼叫 `terminal_output::note()` 的兩處，改用 `print` 後拿掉 `note()`。
- 啟動時的訊息、非互動模式與 `forward-subagent` 的輸出不變。
- 新測試檢查 `src` 內沒有其他檔案直接寫 stderr。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼沒有反斜線，抄寫結果也不應該有。
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 20 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/tests/d247_direct_stderr.rs`
```
//! D-247：會話期間的警告經由 `terminal_output::print` 印出，不疊在即時回覆上。

use oh_my_moda_config::terminal_output;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

/// 可以直接寫 stderr 的檔案與次數：只在啟動時、非互動模式或 `forward-subagent` 執行。
const DIRECT: [(&str, usize); 3] = [("agent.rs", 5), ("loop_/prompt_answer.rs", 3), ("plugin/loading.rs", 2)];

static PRINTS: AtomicUsize = AtomicUsize::new(0);

fn printer(write: &mut dyn FnMut()) {
    PRINTS.fetch_add(1, Ordering::SeqCst);
    write();
}

/// 收集 `dir` 之下直接使用 `eprint` 系列巨集的檔案與次數，略過測試檔。
fn collect(root: &Path, dir: &Path, found: &mut Vec<(String, usize)>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if name == "tests" || name.ends_with("tests.rs") {
            continue;
        }
        if path.is_dir() {
            collect(root, &path, found);
        } else if name.ends_with(".rs") {
            let text = std::fs::read_to_string(&path).unwrap();
            let is_direct = |l: &&str| {
                let used = l.contains("eprintln!(") || l.contains("eprint!(");
                used && !l.contains("terminal_output::print(") && !l.trim_start().starts_with("//")
            };
            let count = text.lines().filter(is_direct).count();
            if count > 0 {
                found.push((path.strip_prefix(root).unwrap().to_string_lossy().into_owned(), count));
            }
        }
    }
}

#[test]
fn only_known_files_write_to_stderr_directly() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = Vec::new();
    collect(&root, &root, &mut found);
    found.sort();
    let expected: Vec<(String, usize)> = DIRECT.iter().map(|(file, n)| (file.to_string(), *n)).collect();
    assert_eq!(found, expected, "會話期間的輸出請用 terminal_output::print");
}

#[test]
fn warnings_go_through_the_registered_printer() {
    terminal_output::set_printer(printer);
    // SAFETY: 本檔的另一個測試不讀寫環境變數。
    unsafe { std::env::set_var("OMMD_HISTORY_BUDGET", "invalid") };
    oh_my_moda_agent::history::resolve_history_budget();
    assert_eq!(PRINTS.load(Ordering::SeqCst), 1);
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/pre_tool_hook.rs`（1 處，用 Edit）

1. 舊：
```
            eprintln!("{warning}");
```
新：
```
            oh_my_moda_config::terminal_output::print(|| eprintln!("{warning}"));
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`（1 處，用 Edit）

1. 舊：
```
                            eprintln!(
                                "warning: Stop hook blocked the stop {} times (limit 2); forcing stop",
                                stop_blocks + 1
                            );
```
新：
```
                            oh_my_moda_config::terminal_output::print(|| eprintln!(
                                "warning: Stop hook blocked the stop {} times (limit 2); forcing stop",
                                stop_blocks + 1
                            ));
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/streaming.rs`（1 處，用 Edit）

1. 舊：
```
                            eprintln!(
                                "warning: Stop hook blocked the stop {} times (limit 2); forcing stop",
                                stop_blocks + 1
                            );
```
新：
```
                            oh_my_moda_config::terminal_output::print(|| eprintln!(
                                "warning: Stop hook blocked the stop {} times (limit 2); forcing stop",
                                stop_blocks + 1
                            ));
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/generate.rs`（3 處，用 Edit）

1. 舊：
```
                eprintln!("warning: fallbackModel：{removed} 個條目被模型政策移除");
```
新：
```
                oh_my_moda_config::terminal_output::print(|| eprintln!("warning: fallbackModel：{removed} 個條目被模型政策移除"));
```

2. 舊：
```
                            eprintln!("{}", format_fallback_notice(&primary, &name, status));
```
新：
```
                            oh_my_moda_config::terminal_output::print(|| eprintln!("{}", format_fallback_notice(&primary, &name, status)));
```

3. 舊：
```
                                eprintln!("notice: model-safeguard-switch from={name} to={to}");
```
新：
```
                                oh_my_moda_config::terminal_output::print(|| eprintln!("notice: model-safeguard-switch from={name} to={to}"));
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/max_turns.rs`（2 處，用 Edit）

1. 舊：
```
            _ => eprintln!(
                "warning: OMMD_MAX_ITERATIONS='{v}' is not a valid positive integer; using the {}",
                source.label()
            ),
```
新：
```
            _ => oh_my_moda_config::terminal_output::print(|| eprintln!(
                "warning: OMMD_MAX_ITERATIONS='{v}' is not a valid positive integer; using the {}",
                source.label()
            )),
```

2. 舊：
```
                    eprintln!(
                        "warning: ignored {} tool call(s) in the wrap-up turn",
                        generation.tool_calls.len()
                    );
```
新：
```
                    oh_my_moda_config::terminal_output::print(|| eprintln!(
                        "warning: ignored {} tool call(s) in the wrap-up turn",
                        generation.tool_calls.len()
                    ));
```

## 步驟 7：`/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/loop_guard.rs`（1 處，用 Edit）

1. 舊：
```
                eprintln!("warning: {var}='{v}' is not a valid positive integer; using default {default}");
```
新：
```
                oh_my_moda_config::terminal_output::print(|| eprintln!("warning: {var}='{v}' is not a valid positive integer; using default {default}"));
```

## 步驟 8：`/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/debug_tools.rs`（1 處，用 Edit）

1. 舊：
```
        eprintln!("{}", format_line(&defs));
```
新：
```
        oh_my_moda_config::terminal_output::print(|| eprintln!("{}", format_line(&defs)));
```

## 步驟 9：`/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/agent.rs`（3 處，用 Edit）

1. 舊：
```
                eprintln!("warning: memory capture failed: {}", e);
```
新：
```
                oh_my_moda_config::terminal_output::print(|| eprintln!("warning: memory capture failed: {}", e));
```

2. 舊：
```
            eprintln!("{}", warning);
```
新：
```
            oh_my_moda_config::terminal_output::print(|| eprintln!("{}", warning));
```

3. 舊：
```
                eprintln!("ommd: scratchpad: {} (session {})", scratchpad.dir.display(), session_id);
```
新：
```
                oh_my_moda_config::terminal_output::print(|| eprintln!("ommd: scratchpad: {} (session {})", scratchpad.dir.display(), session_id));
```

## 步驟 10：`/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/agent/history_injection.rs`（2 處，用 Edit）

1. 舊：
```
                    eprintln!(
                        "ommd: history: injected {} message(s) (~{} tokens); truncated {} earlier message(s) (~{} tokens) [budget: {}]",
                        outcome.kept.len(),
                        kept_tokens,
                        outcome.dropped_messages,
                        outcome.dropped_tokens,
                        budget_label
                    );
```
新：
```
                    oh_my_moda_config::terminal_output::print(|| eprintln!(
                        "ommd: history: injected {} message(s) (~{} tokens); truncated {} earlier message(s) (~{} tokens) [budget: {}]",
                        outcome.kept.len(),
                        kept_tokens,
                        outcome.dropped_messages,
                        outcome.dropped_tokens,
                        budget_label
                    ));
```

2. 舊：
```
                    eprintln!(
                        "ommd: history: injected {} message(s) (~{} tokens) [budget: {}]",
                        outcome.kept.len(),
                        kept_tokens,
                        budget_label
                    );
```
新：
```
                    oh_my_moda_config::terminal_output::print(|| eprintln!(
                        "ommd: history: injected {} message(s) (~{} tokens) [budget: {}]",
                        outcome.kept.len(),
                        kept_tokens,
                        budget_label
                    ));
```

## 步驟 11：`/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/subagent.rs`（1 處，用 Edit）

1. 舊：
```
            eprintln!("Warning: unknown isolation mode '{}', defaulting to 'none'", other);
```
新：
```
            oh_my_moda_config::terminal_output::print(|| eprintln!("Warning: unknown isolation mode '{}', defaulting to 'none'", other));
```

## 步驟 12：`/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/subagent/tool_filter.rs`（1 處，用 Edit）

1. 舊：
```
            eprintln!("Warning: agent type '{}': unknown tool '{name}' in tools, ignored", agent_type.name);
```
新：
```
            oh_my_moda_config::terminal_output::print(|| eprintln!("Warning: agent type '{}': unknown tool '{name}' in tools, ignored", agent_type.name));
```

## 步驟 13：`/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/memory.rs`（1 處，用 Edit）

1. 舊：
```
        eprintln!("ommd: warning: auto memory capture disabled ({reason})");
```
新：
```
        oh_my_moda_config::terminal_output::print(|| eprintln!("ommd: warning: auto memory capture disabled ({reason})"));
```

## 步驟 14：`/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/autocompact.rs`（1 處，用 Edit）

1. 舊：
```
            eprintln!("{OFF_FULL_NOTICE}");
```
新：
```
            oh_my_moda_config::terminal_output::print(|| eprintln!("{OFF_FULL_NOTICE}"));
```

## 步驟 15：`/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/history.rs`（1 處，用 Edit）

1. 舊：
```
                    eprintln!(
                        "ommd: OMMD_HISTORY_BUDGET='{}' is not a valid integer; using default ({} tokens)",
                        raw,
                        default_history_budget()
                    );
```
新：
```
                    oh_my_moda_config::terminal_output::print(|| eprintln!(
                        "ommd: OMMD_HISTORY_BUDGET='{}' is not a valid integer; using default ({} tokens)",
                        raw,
                        default_history_budget()
                    ));
```

## 步驟 16：`/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/skill/binding.rs`（1 處，用 Edit）

1. 舊：
```
                catalog.warnings().iter().for_each(|w| eprintln!("[debug] skills: {w}"));
```
新：
```
                catalog.warnings().iter().for_each(|w| oh_my_moda_config::terminal_output::print(|| eprintln!("[debug] skills: {w}")));
```

## 步驟 17：`/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/scratchpad.rs`（1 處，用 Edit）

1. 舊：
```
            eprintln!("warning: scratchpad: {reason}; scratchpad disabled for this session");
```
新：
```
            oh_my_moda_config::terminal_output::print(|| eprintln!("warning: scratchpad: {reason}; scratchpad disabled for this session"));
```

## 步驟 18：`/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs`（1 處，用 Edit）

1. 舊：
```
            eprintln!("warning: failed to persist output style to .claude/settings.local.json: {e}");
```
新：
```
            oh_my_moda_config::terminal_output::print(|| eprintln!("warning: failed to persist output style to .claude/settings.local.json: {e}"));
```

## 步驟 19：`/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/bash.rs`（2 處，用 Edit）

1. 舊：
```
            eprintln!("warning: invalid OMMD_BASH_TIMEOUT_SECS=
```
新：
```
            oh_my_moda_config::terminal_output::print(|| eprintln!("warning: invalid OMMD_BASH_TIMEOUT_SECS=
```

2. 舊：
```
falling back to 30s");
            oh_my_moda_config::terminal_output::note();
```
新：
```
falling back to 30s"));
```

## 步驟 20：`/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/sandbox/registry.rs`（1 處，用 Edit）

1. 舊：
```
    eprintln!("ommd: warning: {text}");
    oh_my_moda_config::terminal_output::note();
```
新：
```
    oh_my_moda_config::terminal_output::print(|| eprintln!("ommd: warning: {text}"));
```

## 步驟 21：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd status --short`（應為 19 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd commit -m 'D-247: 會話期間的警告改經 terminal_output 印出（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-ommd show --stat HEAD`（應為 20 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/D-247-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit 819a69f98abb5a9cb40b74fd68e5cc7136e57ea0
第 4 項原始輸出：
git status --short：無輸出
git show --stat HEAD：20 files changed, 90 insertions(+), 34 deletions(-)
未跑測試
