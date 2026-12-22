**Task ID:** D-117
**PR:** #603 https://github.com/wusung/oh-my-moda/pull/603
**分支：** D-117-swe-20262209
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-117-swe-20262209
**Head：** e61d69c88e92044c949f1ba998e486baba6ffa3a
**標題：** D-117: 專案層設定不得放寬權限模式
**開立：** task_pr.py 2026-12-22 20:31:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

repo 內的設定檔原本可以自行關閉權限核准：專案層設 `permissions.defaultMode: "bypassPermissions"` 或 `permissions.prompts: "auto"`，`ommd -p` 就會免核准執行 Bash。現在這些值在設定合併前移除，改用較低優先層的值，並在 stderr 印一行警告。

規格：REQ-293 FR-293-13／AC-293-12、REQ-289 FR-289-03／AC-289-04。

## 行為變更

下列值寫在專案層（`ommd.json`／`.yaml`／`.yml`、`.claude/settings.json`／`.yaml`／`.yml`、`.claude/settings.local.json`）時不再生效，資料夾已受信任也一樣：

- `permissions.defaultMode`（與舊鍵 `permissions.mode`，含 PascalCase 舊值）的 `bypassPermissions`、`auto`
- `permissions.prompts` 的 `auto`

替代寫法（任一）：

- 寫在使用者設定 `~/.ommd/settings.json`
- 命令列加 `--permission-mode bypassPermissions` 或 `--permission-mode auto`
- 以 `--settings <檔案>` 明示指定，檔案可放在 repo 內

使用者設定、managed、`--settings`／`OMMD_SETTINGS_FILE` 與命令列旗標不受影響；專案層的其他值（`plan`、`acceptEdits`、`prompts: "none"` 等）照舊生效。

## 做法

- 新增 `settings/layer_merge/project_mode_guard.rs`，由 `merge_paths()` 在合併 `project`／`local` 層之前呼叫。
- 與使用者層或 `--settings` 為同一個檔（canonicalize 後相同）時算使用者層，例如從家目錄啟動時的 `.claude/settings.json`。指向其他位置的符號連結仍算專案層。
- 更新 `docs/usage.md` 與 `oh-my-moda/docs/usage.md`。

## 測試

- 新增 14 項測試，修正前 8 項失敗，其餘 6 項為對照組。含端對端：stub 模型要求 Bash 建立標記檔，專案層設定下標記檔不存在，stdout 無警告、stderr 恰好一行。
- `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast`：2049 passed、0 failed、1 ignored。
- `module_lint.py`：`MODULE-LINT OK`。clippy 由 CI 判定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
