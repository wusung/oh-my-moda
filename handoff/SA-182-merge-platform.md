**Task ID:** SA-182
**PR:** #1037 https://github.com/wusung/oh-my-moda/pull/1037
**分支：** SA-182-swe-20262693
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-swe-20262693
**Head：** 50145eec326de7ca1cb2bffb238509b77e9c9e12
**標題：** 以 Bash 讀取檔案也載入規則，並支援 claudeMdExcludes 與 --add-dir
**開立：** task_pr.py 2026-12-30 16:04:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-182（第 2 批；第 1 批為 PR #1024）
分支: SA-182-swe-20262693
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-swe-20262693
交接單與審查紀錄: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-182-swe-20262693.md
需求: REQ-182（FR-182-04、FR-182-10；AC-182-05、10、14）

## 行為變更

- **以 Bash 讀取檔案也會載入規則**：`cat`、`head`、`tail`、`sed -n`、`nl`、`bat`、`grep`、`rg` 等命令執行成功時，視同讀取該檔案，附上 `paths` 符合的規則。只認列舉的寫法；含變數、萬用字元、管線、`||`、重新導向或背景執行的命令不觸發。權限判斷不變。
- **`claudeMdExcludes`**：列出不要載入的指示檔與規則檔，所有設定層的清單合併。樣式比對絕對路徑，須以 `/` 或 `**` 開頭；連結路徑或目標路徑任一符合即排除。被排除的檔案不讀取、不警告，也不帶入它匯入的檔案。`/code-review` 的審查代理不套用。
- **`--add-dir` 的目錄**：設定 `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1`（或 `OMMD_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1`）後，載入其中的指示檔與沒有 `paths` 的規則。沒有設定時與先前相同；`--bare` 載入的檔案種類不變，`claudeMdExcludes` 同樣適用。

## 改動

- `oh-my-moda-config`：新增 `shell_reads.rs`（判斷命令讀了哪些檔案）、`claude_md_excludes.rs`。
- `oh-my-moda-agent`：`loop_/rule_files.rs`、`loop_/tool_call.rs` 在 Bash 執行後記錄讀取的檔案；`claude_md.rs`、`claude_md/rules.rs` 套用排除並載入 `--add-dir` 目錄。`--add-dir` 的規則與專案規則走同一個載入函式，連結範圍與循環檢查相同。
- 測試：`sa182_rules.rs`、新檔 `sa182_rules_batch2.rs`，以及各模組的單元測試。
- `docs/usage.md`、`docs/notes/swe/SA-182.md`。

## 測試（GitHub Actions，都在最終 commit `50145eec3`）

| crate 與過濾 | 結果 |
|---|---|
| `oh-my-moda-config --lib` | 1187 過，0 失敗（run 52706563636） |
| `oh-my-moda-agent --lib` | 1368 過，0 失敗（run 52706892744） |
| `oh-my-moda-cli sa182_` | 23 過，0 失敗（run 52707163385） |
| `oh-my-moda-cli sa349_` | 7 過，0 失敗（run 52707392545） |
| `oh-my-moda-cli d015` | 5 過，0 失敗（run 52708015003） |

其餘既有的指示檔測試（例如 `claudemd_injection`、`d169_subagent_instructions`）沒有單獨跑，由本 PR 的完整 CI 執行。

較早的 commit `1f221c7dc` 曾有 1 項單元測試失敗（run 52704942447），是測試的斷言不符 gitignore 規則，已改寫。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1037 400bee5bb2b88eb6894fccdf75f55ee777f4bbe7（pr_merge.py）
