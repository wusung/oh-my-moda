**Task ID:** SA-341
**PR:** #692 https://github.com/wusung/oh-my-moda/pull/692
**分支：** SA-341-swe-20262303
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-341-swe-20262303
**Head：** 47226f8d133a56a01083623cd49109552ca6959c
**標題：** SA-341: 載入時警告不支援與不明的 hook 類型
**開立：** task_pr.py 2026-12-23 11:26:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**第 1 張，HTTP 執行功能（FR-305-01～15）由第 2 張處理，不在本 PR 驗收範圍。**

- **Task ID：** SA-341（REQ-305 FR-305-16、FR-305-17）
- **分支：** SA-341-swe-20262303
- **Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-341-swe-20262303
- **交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-341-swe-20262303.md

## 原因
D-075 之後，不支援的 hook 類型（例如 `http`）由擋下變成放行，`-p` 沒有任何提示，使用者會以為檢查還在。

## 行為
- `http`、`prompt`、`agent`、`mcp_tool`：hook 保留，啟動時每個設定檔、事件、類型印一行警告並附數量。
- 其他值與非字串：該 hook 不載入，警告附設定檔、欄位路徑與 `Unknown hook type`，不回顯填寫的值。PreToolUse 時同檔 `permissions` 不套用並 fail-closed，與 `onFailure` 不合法時相同。
- 警告不影響 stdout 與 stream-json，同一行程只印一次。

## 改動
- `settings/hook_types.rs`（新）：類型清單與逐檔檢查。
- `settings/hook_on_failure.rs`：同一次掃描一併檢查 `type`，欄位序號以原始檔為準。
- `settings/layer_merge.rs`：加 2 行呼叫；`settings.rs`：只加模組宣告，行數不變。
- `docs/usage.md`：新增「Hook 類型」一節。`docs/notes/swe/SA-341.md`：任務筆記。

## 驗收條件
- AC-305-11。例外：本 PR 的 `http` 也要警告，「只有 `command` 與 `http` 沒有警告」留到第 2 張。
- AC-305-12。
- 使用者、專案、local、`--settings`、managed 各一例；`--setting-sources` 與 `--safe-mode` 排除的層不警告。
- 既有 hook 測試全部通過，斷言未刪減。

## 測試
- `cargo check --workspace --tests` 通過。
- 併 main 前完整測試 2793 通過、1 失敗；併 main 後 config、hooks、agent、cli 2656 通過、1 失敗。兩次都是已知偶發的 `file_access::tests::output_is_unchanged_without_rules`，重跑通過（agent lib 505/505）。

## 說明
- 「Matching actions are blocked…」句尾只在 PreToolUse 出現，因為 `onFailure: "block"` 對 Stop、Interrupt 無效（REQ-145）。
- ommd 不載入外掛的 hook，所以外掛的 hook 不會警告。

## Commits
- 47226f8d1 Merge branch 'main' into SA-341-swe-20262303
- 91b1b1dc8 SA-341: 載入時警告不支援與不明的 hook 類型

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #692 741dc1c1dadbb9dd77f47bdd5fb89ad074c1d9c5（pr_merge.py）
