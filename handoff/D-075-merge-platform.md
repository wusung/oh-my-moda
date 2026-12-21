**Task ID:** D-075
**PR:** #583 https://github.com/wusung/oh-my-moda/pull/583
**分支：** D-075-swe-20262164
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-075-swe-20262164
**Head：** 2f171c91d8ac2c2df0474b52e8e67ee6b63cd5da
**標題：** D-075: PreToolUse hook 失敗改為不阻擋，對標 Claude Code
**開立：** task_pr.py 2026-12-22 05:56:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要
PreToolUse hook 失敗時不再阻擋工具，對標 Claude Code（REQ-145 FR-145-02，AC-145-06）。

- 失敗＝exit code 非 0／2、無法啟動（含 sh 127）、30 秒逾時、`permissionDecision` 不是 `allow|deny|ask|defer`、不支援的 hook type。工具照常執行，後續 hook 也照跑。
- exit 2 與 JSON deny 維持阻擋。Stop／Interrupt 不變。
- 提示依 PM 裁決 OQ-1＝A：互動模式顯示 `PreToolUse:<工具> hook failed` 與細節；`-p` 不印；細節不送模型（debug log 可查）。
- `loop_.rs` 的 hook 段移到新檔 `loop_/pre_tool_hook.rs`，module baseline 下修（`permission.rs::decide` 本來就已符合，由 `--write-baseline` 一併移除）。

## 出版限制（合入前後請核對）
**必須與 SA-311（`onFailure: "block"`）同一個 rc 出版，不得單獨上線**（FR-145-10）。單獨出版會出現「防護 hook 壞了就放行」的空窗；出版前防護 hook 要先設 `"onFailure": "block"`。目前 main 上沒有 SA-311 的實作。changelog 須列為行為變更。

## 額外改動
獨立 commit 修正 `sa043_permission_prompts` 的測試 mock：GET `/v1/models` 佔掉第一個腳本回覆，7 項 ac043 在未改動的基準 7f76e459f 上同樣失敗。只改測試，讓本機測試全綠；與 backlog `MAIN-CI-fail-904d240601a1` 的 sa043 部分重疊。

## 驗證
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`（分成 lib/bins/examples、doc、integration 三次執行）：1951 passed、0 failed、1 ignored
- `module_lint.py`：OK
- 新增測試：exit 1／腳本不存在／非法 JSON 決策、逾時、失敗後的 exit 2 仍阻擋、`ommd -p` 端到端（工具有執行、stdout／stderr 靜默、模型看不到 hook stderr）
- 未驗證：互動模式畫面未以 TTY 實測（AC-145-06 的 herdr pane 項目，需部署後驗收）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #583 03c69be96ccfd5e3eaeda94ab91669a7c1e424e9（pr_merge.py）
