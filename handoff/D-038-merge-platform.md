**Task ID:** D-038
**PR:** #444 https://github.com/wusung/oh-my-moda/pull/444
**分支：** D-038-swe-20261905
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-038-swe-20261905
**Head：** 80145a1486160b7acbb0d552cb729ad9ca979a91
**標題：** D-038: is_error 改結構化判定（移除 Error 字串猜測）
**開立：** task_pr.py 2026-12-20 08:00:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-038：tool_result is_error 改由結構化結果判定

- Task ID：D-038（defect，High）
- 分支：`D-038-swe-20261905`
- worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-038-swe-20261905`
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-038-swe-20261905.md`；本輪修正：`handoff/D-038-swe-20261916.md`

### Commits（`git log --oneline main..HEAD`）
```
80145a148 D-038: merge main 解 module-baseline.json 衝突，依合併結果重算 loop_.rs 基準
cb939a7d3 D-038: tool_result is_error 改由結構化結果判定，移除字串猜測
```

### 本次修正（退回原因：與 main 衝突）
- `git merge main`（未 rebase／force）。衝突僅 `scripts/module-baseline.json`：main 經 SA-196／SA-103 已下修 loop_.rs 基準，本分支也改同幾行。
- 處置：取 main 版，再在合併結果上 `module_lint.py --repo . --write-baseline` 重算：loop_.rs file 1287→1278、run 138→135、run_streaming 216→208（process_tool_call 維持 120）。
- `loop_.rs` 自動合併；核對 `git diff <merge-base> main -- loop_.rs`，main 對字串判斷段只有搬移、無新增規則；合併後 `rg 'contains\("Error"\)' loop_.rs` 無輸出。
- 新增 `docs/notes/swe/D-038.md` 筆記。

### 原改動（不變）
| 檔案 | 原因 |
|---|---|
| `oh-my-moda/crates/oh-my-moda-agent/src/loop_/tool_error.rs`（新） | `invoke_result_failed`：exec 形狀且 status≠0 或 null → 失敗（對標 Claude Code：Bash 非 0 為 is_error） |
| `oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs` | invoke 回 Ok 時以 tool_error 判定；run／run_streaming 直接採用 process_tool_call 的 is_error，刪除全部字串猜測 |
| `oh-my-moda/crates/oh-my-moda-agent/tests/tool_result_is_error_structured_test.rs`（新） | (a) 成功輸出含 Error→false（假工具＋真 Bash exit 0）；(b) Bash exit 1→true；(c) 工具 Err→true；(d) 權限拒絕→true |
| `scripts/module-baseline.json` | loop_.rs 變小，下修基準 |

### 驗收條件
- 成功輸出含 "Error" 不標 is_error；Bash exit≠0 標 is_error；工具 Err／權限拒絕標 is_error（run 與 run_streaming 皆同）。
- loop_.rs 不再有 `contains("Error")`／`contains("error:")`／`starts_with("exit code: ")` 猜測。

### 測試證據（合併 main 後）
- `cargo check --workspace --tests`：`Finished`，無 error
- `cargo test --workspace --no-fail-fast`：exit 0，無失敗
  - `tool_result_is_error_structured_test`：`test result: ok. 5 passed; 0 failed`
  - `tool_result_is_error_test`（D-035）：`test result: ok. 5 passed; 0 failed`
- `module_lint.py --repo .`：`MODULE-LINT OK 359`

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #444 c05267d14ea2890c441fb5f8b280730238eaa3b5（pr_merge.py）
