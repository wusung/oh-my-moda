**Task ID:** SA-095
**PR:** #423 https://github.com/wusung/oh-my-moda/pull/423
**分支：** SA-095-swe-20261885
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-095-swe-20261885
**Head：** 85f4575330a4382af766a66042f7cfc3bb0d8ffe
**標題：** SA-095: handle /output-style locally in --print (FR-075-07)
**開立：** task_pr.py 2026-12-20 03:18:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 改了什麼（REQ-075 FR-075-07，修 PM 判定 FAIL #1-1c）
- `crates/oh-my-moda-agent/src/slash_commands/output_style.rs`（新）：從 `handle_output_style` 抽出共用純函式 `list_output_styles`／`resolve_output_style`（不分大小寫，回傳正式名稱）／`write_output_style_local_settings`；互動路徑改呼叫同一組函式，訊息與行為不變。
- `crates/oh-my-moda-cli/src/commands/default/print_output_style.rs`（新）：`-p` 提示去頭尾空白後為 `/output-style [風格]` 時本地處理、不送模型——
  - 無參數：stdout 列出可用風格，exit 0
  - 已知風格：寫 `.claude/settings.local.json` 的 `outputStyle`（保留其他欄位），stdout 印確認，exit 0
  - 未知風格／寫檔失敗：stderr 報錯，exit 1
- `default.rs`：`mod` 宣告＋建好 print agent 後一行呼叫；同函式內合併一行重複註解，讓 `run` 行數維持在 module-lint 基準（287）。
- 未改互動路徑行為、output style 載入／注入邏輯、其他 slash 指令。

## 測試
- `cargo check --workspace --tests`：Finished，無錯誤。
- 新整合測試 `crates/oh-my-moda-cli/tests/sa095_print_output_style.rs`（記錄型假端點）：5 passed（不送模型＋寫 Concise、保留其他欄位＋大小寫不分、未知風格 exit 1 且不寫檔、無參數列出、非指令提示仍送模型）。
- `cargo test --workspace --no-fail-fast`：其餘全數通過；唯一失敗為 `oh-my-moda-agent` lib 的 `tool::todo::tests::{mark_complete_sets_completed,remove_removes_item}`，屬既有 flaky（測試以 `env::set_var` 設全域 `OMMD_SESSIONS_DIR`／`OMMD_SESSION_ID`，平行時互相覆寫）；`--test-threads=1` 連跑兩次 6/6 通過，本 PR 未碰該模組。
- `scripts/py/module_lint.py`：`MODULE-LINT OK 331`。
- 驗收腳本 `tests/acceptance/SA-095.sh` 對本分支 debug 執行檔：**1c PASS**（送模型提示為空、`outputStyle=Concise`、輸出 `Output style set to Concise. Saved to .claude/settings.local.json.`）；#1、#2、#4、#5、#6 PASS；#3 FAIL 僅因未經 moda_env.py、無真實模型端點（3b），3a／3c 確定性部分通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #423 a862504712b43bf565a08e7d14dedadbb41a009f（pr_merge.py）
