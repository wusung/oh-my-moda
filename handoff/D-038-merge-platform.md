**Task ID:** D-038
**PR:** #444 https://github.com/wusung/oh-my-moda/pull/444
**分支：** D-038-swe-20261905
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-038-swe-20261905
**Head：** cb939a7d3509b65fc8e195c04ce01b938a51d497
**標題：** D-038: is_error 改結構化判定（移除 Error 字串猜測）
**開立：** task_pr.py 2026-12-20 06:13:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-038：tool_result is_error 改由結構化結果判定

- Task ID：D-038（defect，High）
- 分支：`D-038-swe-20261905`
- worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-038-swe-20261905`
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-038-swe-20261905.md`

### Commits（`git log --oneline main..HEAD`）
```
cb939a7d3 D-038: tool_result is_error 改由結構化結果判定，移除字串猜測
```

### 問題
`loop_.rs` 兩處以 `contains("Error")`／`contains("error:")`／`starts_with("exit code: ")` 猜 is_error：
- 成功輸出含 "Error"（讀檔、grep）被誤標為錯誤。
- Bash 回 `Ok({"stdout","stderr","status"})`，`result.to_string()` 是 JSON，`starts_with("exit code: ")` 永遠不中 → Bash exit≠0 反而漏標。

### 改動檔與原因
| 檔案 | 原因 |
|---|---|
| `oh-my-moda/crates/oh-my-moda-agent/src/loop_/tool_error.rs`（新） | `invoke_result_failed`：exec 形狀且 status≠0 或 null → 失敗（對標 Claude Code：Bash 非 0 為 is_error） |
| `oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs` | invoke 回 Ok 時以 tool_error 判定；run／run_streaming 直接採用 process_tool_call 的 is_error，刪除全部字串猜測（1368→1359 行） |
| `oh-my-moda/crates/oh-my-moda-agent/tests/tool_result_is_error_structured_test.rs`（新） | (a) 成功輸出含 Error→false（假工具＋真 Bash exit 0）；(b) Bash exit 1→true；(c) 工具 Err→true；(d) 權限拒絕→true；每案驗 run 與 run_streaming |
| `scripts/module-baseline.json` | loop_.rs 變小，`--write-baseline` 下修（file 1368→1359、run 206→203、run_streaming 223→215） |

### 測試證據
- 修改前：`test result: FAILED. 2 passed; 3 failed`（(a) 兩案誤標、(b) 漏標）
- 修改後：`test result: ok. 5 passed; 0 failed`；D-035 `tool_result_is_error_test`：`ok. 5 passed; 0 failed`
- `cargo check --workspace --tests`：無 error
- `cargo test --workspace --no-fail-fast`：除兩個與本單無關的既有不穩定測試外全綠——`tool::todo::tests::remove_removes_item`（測試間共用 env var 競態，`--test-threads=1` 6/6 過，tool/todo 與 main 無差異）、`sa201_paste_collapse` 2 案（全量負載下 PTY 逾時，單獨重跑 4/4 過）
- `rg -n 'contains\("Error"\)' crates/oh-my-moda-agent/src/loop_.rs`：無輸出
- `module_lint.py --repo .`：`MODULE-LINT OK 337`

🤖 Generated with [Claude Code](https://claude.com/claude-code)
