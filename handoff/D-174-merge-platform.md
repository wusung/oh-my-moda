**Task ID:** D-174
**PR:** #668 https://github.com/wusung/oh-my-moda/pull/668
**分支：** D-174-swe-20262280
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-174-swe-20262280
**Head：** bdf9410632866aadc004227ae64599ea3ea5e2ca
**標題：** D-174: safe mode 與環境變數不再繞過 managed 政策與權限規則
**開立：** task_pr.py 2026-12-23 07:21:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
`--safe-mode` 以前直接回傳預設設定，管理者政策與所有權限規則都跟著失效；`OMMD_MANAGED_SETTINGS_FILE` 也能讓系統的 managed 檔被忽略。這個 PR 修正這兩個繞過方式。

- Task ID：D-174（REQ-051 FR-051-03～08）
- 分支：`D-174-swe-20262280`
- worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-174-swe-20262280`
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-174-swe-20262280.md`

## 行為變更

- safe mode 改為照常載入各層設定，只移除自訂項目（使用者與專案的 hooks、狀態列，以及技能路徑、快捷鍵、自訂輸出樣式）。權限規則、模式閘門、managed 政策與 managed hooks 都生效。
- `model`、`sandbox`、`defaultMode`、`additionalDirectories` 等一般設定在 safe mode 也照常套用；以前會被忽略。
- 設定檔損毀時，safe mode 與一般模式一樣拒絕需要權限的呼叫，並指出檔案。
- safe mode 不採用專案與 local 層的 allow 規則，並顯示警告。目前沒有資料夾信任判定，已信任的專案也一樣；D-113 合入後需調整。
- `/etc/oh-my-moda/managed-settings.json` 存在時一律採用，讀不到或損毀時拒絕，不改用環境變數指定的檔。環境變數被忽略時警告一次。
- safe mode 的啟動訊息與 `--help` 改為說明停用與保留的項目。

## 改了哪些檔

- `oh-my-moda-config`：新增 `managed_path.rs`（唯一的路徑判斷）與 `settings/safe_mode.rs`（移除自訂項目）；`settings.rs`、`layer_merge.rs`、`block.rs`、`classifier_model.rs`、`autocompact_window.rs` 改用它們。
- `oh-my-moda-cli`：新增 `setup/safe_mode_notice.rs`；`doctor` 顯示實際採用的檔案；safe mode 不清理過期的工作階段。
- 測試：新增 `d174_safe_mode_policy.rs`（24 項）。三個既有測試原本驗證「safe mode 不讀設定」，已依新規格改寫。
- 文件：`docs/usage.md`、`README.md`、`oh-my-moda/docs/safe-mode.md`。`usage.md` 的安全提醒保留，改為註明 v0.11.0 之前的版本適用。

## 驗收條件

AC-051-04～10、12、13、15（只含 `model`）、16、17；各條對應的測試列在交接單。AC-051-05 的「未信任專案 allow，兩種模式相同」要等 D-113，目前只有 safe mode 不採用。

## 測試

- `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 2499 過、0 失敗（`390b65548`）。
- 之後只併入沒有動 crates 的 main，並補 2 項測試；重跑該測試檔 24 過、0 失敗，沒有再跑全量。
- `module_lint` 通過。

## Commits

```
bdf941063 D-174: 補 ask 規則與 --disallowedTools 的端到端測試
4a0fd560d Merge branch 'main' into D-174-swe-20262280
390b65548 Merge branch 'main' into D-174-swe-20262280
4d3f297e2 D-174: 測試等 PTY 輸出讀完再檢查畫面
65e342ffe Merge branch 'main' into D-174-swe-20262280
9eb18b445 Merge branch 'main' into D-174-swe-20262280
4196974a7 D-174: safe mode 與環境變數不再繞過 managed 政策與權限規則
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #668 526c32b88deba64c33bfc40639dcf3376ed32985（pr_merge.py）
