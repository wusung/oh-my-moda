**Task ID:** D-187
**PR:** #786 https://github.com/wusung/oh-my-moda/pull/786
**分支：** D-187-swe-20262390
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262390
**Head：** 9ef251149c70222fb1be511bc9c7225a37ae4e0b
**標題：** D-187: 子程序不得由 /proc 讀到 ommd 行程的金鑰
**開立：** task_pr.py 2026-12-24 22:17:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
ommd 啟動後 `/proc/<pid>/{cwd,exe,fd}` 對其他行程不可讀（D-187），清理腳本因此會誤判執行中的 ommd 工作目錄為未使用。本 PR 改讓 ommd 登記自己的工作目錄，腳本改讀登記。

**Task ID：** D-187　**分支：** D-187-swe-20262390　**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262390

## 本次修正（回應 D-187-verify-fail.md）
- 登記：`${XDG_STATE_HOME:-$HOME/.local/state}/oh-my-moda/active/<pid>`，內容 `<pid_start>\t<cwd>`。ommd 於 `protect()` 之後登記；正常返回與 SIGTERM 刪除；啟動時清除已死 pid 或 pid_start 不符的殘檔。寫入失敗只印一行警告。
- `scripts/py/tmp_gc.py`、`scripts/wt-cleanup.sh`：登記的 pid 存活且 pid_start 相符 → 其 cwd 視為使用中；登記目錄讀不到或格式錯誤 → 不刪並印原因（失敗關閉）。兩者以 `scripts/py/ommd_active.py` 共用同一讀取邏輯。
- 非阻擋項：`mount_check.rs` statx 回 ENOSYS 時退回 `name_to_handle_at`；註解版本統一為 5.13。

## 驗收對照
- R1 執行中不刪：`test_tmp_gc.py::test_registry_live_ommd_cwd_kept`；`wt-cleanup-test.sh` 的「登記存活 → late1 ACTIVE」「登記存活時 --apply 不刪」。
- R2 無 ommd 行程時同舊行為：`test_no_registry_deletes_as_before`；`wt-cleanup-test.sh` 刪除登記後 late1 回到 MERGED。
- R3 pid_start 不符不視為使用中：`test_registry_pid_reuse_not_in_use`；`wt-cleanup-test.sh`「pid_start 不符」。
- R4 登記目錄不可讀 → 不刪：`test_registry_unreadable_fails_closed`、`test_registry_malformed_fails_closed`；`wt-cleanup-test.sh`「登記目錄不可讀」「登記格式錯誤」。
- R5 D-187 environ／mem 測試仍通過，既有斷言未改。
- 測試使用假 /proc（OMMD_ACTIVE_PROC）與暫存 HOME，不讀真實行程，不執行真實刪除。

## 為何改了三個既有測試（HOME 快照）
ommd 啟動會建立登記目錄，這些快照測試原本斷言「失敗命令不改 HOME」。依 lead 裁決（D-187-registry-path-lead.md）只做窄排除：
- `d141_sandbox_settings.rs`：快照略過 `.local/state/oh-my-moda/active`；其祖先目錄 `.local`、`.local/state`、`.local/state/oh-my-moda` 只略過目錄項本身，仍遞迴比對內容。
- `d267_plugin_init.rs`：同上（`walk` 內相同規則）。
- `d235_worktree_state.rs`：`l9_session_id_cannot_name_another_file` 原斷言 `home/.local/state` 不存在，改為 `home/.local/state/ommd`（產品狀態目錄）不存在。此處比原斷言窄，lead 請確認。

## 測試
- `cargo check --workspace --tests`：Finished（rc=0）。
- `cargo test --workspace --no-fail-fast`：EXIT=0，passed=4478 failed=0（log：/home/ubuntu/Workspace/ommd-sandbox/d187-logs/test2.log）。
- `bash scripts/tests/wt-cleanup-test.sh`：WT-CLEANUP-TEST PASS 77。
- `python3 -I -m unittest discover -s scripts/tests -p 'test_tmp_gc.py'`：22 OK。
- `module_lint.py`：MODULE-LINT OK。
- 未在舊核心（5.8–5.12）與 macOS 實跑；statx 退回路徑只靠讀碼驗證。

## 已知限制
- `process::exit` 與 SIGKILL 不會刪登記，留下的殘檔由下一次 ommd 啟動清理；腳本以 pid 存活與 pid_start 判定，殘檔不會造成誤判使用中。
- 本 PR 不處理 `wt_sweommd.py`、`wt_target_gc.py`、`park_wait.py` 的 `/proc` 讀取，已依 lead 裁決交 coordinator（GC-ommd-proc-hidden）。

## 提交
- 9ef251149 D-187: 清理腳本改讀 ommd 登記檔，修正 /proc 不可讀造成的誤判

🤖 Generated with [Claude Code](https://claude.com/claude-code)
