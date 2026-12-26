**Task ID:** D-268
**PR:** #774 https://github.com/wusung/oh-my-moda/pull/774
**分支：** D-268-swe-20262384
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-268-swe-20262384
**Head：** ea40efb0da2bf0d5e255a4776ee7f9230db94814
**標題：** D-268: --settings 沒有載入時結束，旗標的相對路徑以啟動目錄解析
**開立：** task_pr.py 2026-12-24 16:24:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
`--settings` 指定的設定沒有載入時，ommd 以前仍照常執行，其中的 `deny` 規則不生效。本 PR 讓它直接結束，並修正造成設定載入失敗的路徑問題。

## 行為變更

- `--settings` 的檔案不存在、不是一般檔案、無法讀取，或行內 JSON 語法錯誤：說明原因，結束碼 1。檢查早於建立 worktree、啟動背景行程、`respawn` 終止舊行程與送出請求。行內 JSON 的錯誤訊息只有行號與欄位。
- 內容損壞的設定檔維持現行 fail-closed。
- 取路徑的旗標與 `OMMD_SETTINGS_FILE` 以啟動目錄解析，加 `--worktree`、`--background` 與 `respawn` 也一樣。集中在 `cli/src/args/launch_paths.rs`。
- `--background` 或 `--worktree` 搭配不存在的 `--mcp-config`、`--plugin-dir`：在前景報錯，結束碼 1。
- 行內 JSON 不再寫到固定的 `/tmp/ommd-settings-override.json`，改存成每個行程專用的檔案（`~/.local/state/ommd/settings/`，目錄 0700、檔案 0600），結束時移除。

## 請留意

- 家目錄唯讀時，行內 `--settings` 會以結束碼 1 結束，包括在沙箱內再執行 `ommd`。
- `--settings <(…)` 不是一般檔案，會被拒絕。
- `tempfile` 由 config crate 的 dev-dependencies 移到 dependencies。
- 啟動順序：檢查 `--settings` 並轉為絕對路徑 → proxy_check（D-245）→ 信任判定 → 建立 worktree。

## 測試

- 新增 `d268_settings_path.rs`（10 項）與 `d268_inline_settings.rs`（6 項），全部通過。未修正的程式上執行其中 15 項，14 項失敗。
- 併 main 後執行 67 個既有與新增的整合測試程式，修正測試環境與測試資料後全部通過；config、agent 單元測試通過。既有斷言沒有修改。
- `cargo check --workspace --tests` 與 `module_lint.py` 通過。
- 完整的 workspace 測試沒有在本機執行，以 CI 為準。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #774 93712265d99ffb2d20593936d6ef0118adeac967（pr_merge.py）
