**Task ID:** D-060
**PR:** #514 https://github.com/wusung/oh-my-moda/pull/514
**分支：** D-060-swe-20262003
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20262003
**Head：** 2a49387c8ee7b00267d34b010f03240974a4208b
**標題：** D-060 Redo: max_tokens 依模型清單上限與 context、critique 恢復 rc.11
**開立：** task_pr.py 2026-12-20 18:08:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-060 重推（PR #514 與 main 衝突）

- **Task ID：** D-060
- **分支：** D-060-swe-20262003
- **Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20262003

### 本次修正與原因
1. `git merge main`（不 rebase）。衝突只在 `crates/oh-my-moda-model/src/anthropic.rs`：main（SA-221）在 `with_default_max_tokens` 前插入 `with_key_resolver`／`missing_key_error` 並改該函式註解。保留 main 的兩個函式，`with_default_max_tokens` 用本分支註解（D-060 Redo：固定預設只認 `--max-tokens`／`OMMD_MAX_TOKENS`）。`resolve_max_tokens` 拿的是 `get_api_key()`（含 key_resolver）解析後的金鑰，與 SA-221 相容。
2. main 新增的兩個測試 stub 未處理本任務新增的 GET `/v1/models`：
   - `cli/tests/sa039_forward_subagent_text.rs`：GET 吃掉一筆腳本回覆 → `(mock script exhausted)`。
   - `cli/tests/sa221_auth_request_path.rs`：GET 被記成一次請求 → `[true, true]` ≠ `[true]`。
   - 修法同既有 19 個 mock：GET 回 404（＝清單沒有上限），不佔腳本回覆、不記錄。
3. 筆記：`docs/notes/swe/D-060.md` 加 `## 2026-12-20 swe-20262030`。

### commits（main..HEAD）
```
2a49387c8 D-060: merge main 解 anthropic.rs 衝突（SA-221 with_key_resolver 插入點），sa039／sa221 stub 對 GET /v1/models 回 404
764fa595e D-060: Redo 依模型清單輸出上限與 context 取 max_tokens、critique 恢復 rc.11
```

### 驗證
- `cargo check --workspace --tests`：`Finished dev profile`。
- `cargo test --workspace --no-fail-fast`：121 個 binary ok；FAILED 9 個，逐一處理：
  - `sa039_forward_subagent_text`、`sa221_auth_request_path`：本任務互動，已修；重跑 `5 passed; 0 failed`、`6 passed; 0 failed`。
  - `d018_input_echo`、`sa201_paste_collapse`：全套高負載 PTY 逾時；單獨重跑 `4 passed; 0 failed`、`4 passed; 0 failed`。
  - `d057_print_permission_mode`(4)、`sa104_background_flow`(1)、`sa133_unchecked_action`(5)、`sa202`(2)、`sa202_interactive_tools`(1)：**main 既有紅燈**（D-064 未設模型不送請求）。以 main 13922c7f6 的暫時 worktree 對照跑同 binary，失敗數完全相同（4／1／5／2／1），與本 PR 無關，不在本任務範圍。
- `module_lint.py`：`MODULE-LINT OK 455`。

### 驗收條件（沿用上一輪 PR 說明）
- 1b／1b2：模型清單 `max_output_tokens=8192` → 送 8192（不帶 `--model` 亦同）。
- 1c：context 8000 → ≤ 4000。
- 清單無上限 → 32000；明確設定（`--max-tokens`／`OMMD_MAX_TOKENS`／`CLAUDE_CODE_MAX_OUTPUT_TOKENS`）照設定、不夾。
- 5a／5c：critique 只認 `OMMD_MAX_TOKENS`，否則 16384；不讀 `CLAUDE_CODE_MAX_OUTPUT_TOKENS`、不抓清單。
- 驗收腳本需補 `export OMMD_MODEL=moda`（D-064 之後所有 rc 都會遇到），交 lead／qa。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
