**Task ID:** SA-197
**PR:** #662 https://github.com/wusung/oh-my-moda/pull/662
**分支：** SA-197-swe-20262278
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-197-swe-20262278
**Head：** dd6c4636dae005a020055f701089107801beca9c
**標題：** Redo scratchpad 警告只印一次、拒用符號連結、隨保留期清理刪除、補 --help
**開立：** task_pr.py 2026-12-23 06:42:46（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-197（Redo）
**分支：** SA-197-swe-20262278
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-197-swe-20262278
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-197-swe-20262278.md

`git log --oneline main..HEAD`：
```
dd6c4636d SA-197: Redo scratchpad 警告只印一次、拒用符號連結、隨保留期清理刪除、補 --help
```

## 逐條對應退回原因
| 退回項 | 修正 | 測試 |
|---|---|---|
| 3c（AC-197-03）互動模式警告出現 3 次 | 啟動時建立失敗即記為本 session 停用，之後不再嘗試；警告每個行程只印一次 | `unusable_root_warns_once_across_interactive_turns` |
| 6b（AC-197-06）逐字稿清掉後 scratchpad 仍在 | 保留期清理刪除會話紀錄時一併刪除；沒有會話紀錄且過期的也刪；不跟隨符號連結；`ommd purge` 不刪 | `retention_sweep_removes_scratchpad_with_its_session`、`purge_keeps_scratchpad_until_it_is_stale`、`retention/scratchpad/tests.rs` |
| 7（AC-197-07）`ommd-<uid>` 是符號連結時照用 | 由 `ommd-<uid>` 到 `scratchpad` 逐層檢查，任一層是符號連結、非目錄或屬於他人即警告並停用 | `symlinked_tree_is_refused`、`scratchpad_disabled_when_any_level_is_a_symlink_or_file` |
| FR-197-10 `--help` 缺說明 | 補上生命週期、交付物寫回專案、bare 模式下模型不知道路徑 | `help_documents_scratchpad` |

相關修正：`-p` 的 scratchpad 原本用隨機 id，與逐字稿 id 不同，清理時找不到；改為同一 id。

## 驗收注意
- 「沒有會話紀錄的目錄」是否過期，看整棵 `<session-id>` 目錄中最新的修改時間（改寫既有檔案不會更新目錄 mtime，只看目錄會刪掉使用中的 scratchpad）。測試時要把目錄內所有項目一起改舊，例如 `find <dir> -exec touch -d '5 days ago' {} +`。
- 會話紀錄只查目前的 sessions 目錄。同一 uid 以不同 HOME 或 `OMMD_SESSIONS_DIR` 執行、又共用 `/tmp` 時，另一邊超過保留期未修改的 scratchpad 會被視為沒有紀錄而刪除。測試請設 `OMMD_TMPDIR`；`SA-176.sh` 與 `session_retention_startup.rs` 已加上。

## 未做
- 4c（`..` 繞過核准）：D-164 已修正並合入 main。
- 兩個 block 鍵對 scratchpad 的豁免（FR-197-02、REQ-172 FR-172-09）：不在 backlog 列出的本次重做範圍。
- AC-197-10 Windows：本機無法執行，沿用既有單元測試；Windows 路徑不變，但不再多建一個 `ommd-0` 目錄。

## 本機驗證
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`，分成 `--lib --bins`、`--doc`、`--test '*'` 執行，三者 rc=0；合計 182 組、2392 passed、0 failed。
- `module_lint.py`：MODULE-LINT OK。
- 驗收腳本 `SA-197.sh` 未執行，由 QA 重驗。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #662 6e1348468ba61a5c133769161417e206fe55e394（pr_merge.py）
