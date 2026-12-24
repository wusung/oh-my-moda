**Task ID:** D-187
**PR:** #804 https://github.com/wusung/oh-my-moda/pull/804
**分支：** D-187-swe-20262397
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262397
**Head：** ddb51dfbe714be96ecd0184ca29840f65471885b
**標題：** D-187: 子程序不得由 /proc 讀到 ommd 行程的金鑰
**開立：** task_pr.py 2026-12-25 06:51:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**大量刪除：** 否（功能改動；不含搬移）

**Task ID：** D-187　**分支：** D-187-swe-20262397　**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262397
**接續：** review FAIL（head e1ea711e0，`handoff/D-187-verify-fail.md` 末段）與前幾輪未解項目的處置。

## 本輪變更（ddb51dfbe）
- **登記 cwd 跟隨目錄改變（review FAIL e1ea711e0）**：EnterWorktree（`enter_worktree_tool.rs`）、ExitWorktree（`exit_worktree_tool.rs`）、`--worktree`（`setup.rs`）改用 `oh_my_moda_agent::cwd_observer::set_current_dir`，切換後通知 CLI 改寫 `~/.local/state/oh-my-moda/active/<pid>` 的 cwd 列（pid_start、exe 不變）。
- **失敗關閉**：改寫失敗印一行警告，並把登記改成無法解析的內容；`ommd_active.py` 讀到格式錯誤即退出 1，`tmp_gc.py`／`wt-cleanup.sh` 不刪除。
- 新增測試：`rewrite_entry_replaces_cwd_and_keeps_pid_start_and_exe`、`rewrite_entry_failure_leaves_fail_closed_marker`。
- `docs/notes/swe/D-187.md`：swe-20262424 筆記。

## 本機測試（ddb51dfbe）
- `cargo check --workspace --tests`：`CHECK_EXIT=0`
- `cargo test --workspace --no-fail-fast`：`TEST_EXIT=0`，passed=4587、failed=0
- `python3 -I -m unittest discover -s scripts/tests -p test_tmp_gc.py`：Ran 30，OK
- `bash scripts/tests/wt-cleanup-test.sh`：`WT-CLEANUP-TEST PASS 80`
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 1032
- `git merge-tree --write-tree HEAD main`：無衝突（main 目前 60d28df0c；未再 merge，CI 為最終判定）

## /proc 消費者盤點與處置（PM 2026-12-25 要求列出）
| 消費者 | 讀取對象 | 處置 |
|---|---|---|
| `scripts/py/tmp_gc.py` | cwd／exe／fd | 登記 cwd、exe 併入聯集；fd 不保護（已知限制，見下） |
| `scripts/wt-cleanup.sh` | cwd | 登記 paths 併入 `PCWDS`；讀不到登記 → `--apply` 拒絕 |
| `crates/oh-my-moda-cli/src/commands/background/identity.rs` | 他行程 exe | 未改：讀不到即視為不同行程（安全側） |
| `scripts/py/wt_target_gc.py` | cwd | **未做**：lead 2026-12-24 裁決排除於本 PR，交 coordinator（GC-ommd-proc-hidden）。**執行中 ommd 所在的 `oh-my-moda/target` 仍可被刪，待 lead 重裁定** |
| `scripts/py/wt_sweommd.py` | cwd／exe | **未做**：同上（lead 2026-12-24 排除）。**待 lead 重裁定** |
| `scripts/py/sandbox_gc.py` | cwd | **未做**：不在 lead 排除清單，但目錄在 `ommd-sandbox/`（非 TMP）；PM 2026-12-25 裁定不擴大保護到 TMP 以外，且無 lead 裁定。**待 lead 裁定** |
| `scripts/pump.sh`、`scripts/cargo-limit.sh`、`scripts/py/regress_ctl.py` | cwd／fd／cmdline | 未改，未逐一判定對 ommd 行程的影響；待 lead 裁決 |

## 已知限制
- fd：ommd 以開啟檔案占用的 TMP 內 `ommd-*` 目錄，若 cwd 與 exe 都不在其內，閒置達 `TMP_GC_AGE`（預設 6 小時）後可被 `tmp_gc.py --apply` 刪除。依 PM 2026-12-25 裁定不做保護，已寫入 docs/usage.md 與 docs/changelog.md（D-187 段）。
- 登記在 SIGKILL、`process::exit` 時留下殘檔，由下次啟動的 `prune_stale` 清理；殘檔期間以 pid 存活與 pid_start 判定。
- enroll 失敗（已印警告）時無登記，清理腳本對該行程的 cwd 無保護；與 lead 裁決 2（寫入失敗只警告）一致。
- 兩套「使用中」機制並存（registry：本分支；proc_guard：main）。本 PR 採聯集（任一判為使用中即保留）。

## 驗收（R1–R6）
- R1 執行中不刪：`test_registry_live_ommd_cwd_kept`
- R2 無登記同舊行為：`test_no_registry_deletes_as_before`
- R3 pid_start 不符不視為使用中：`test_registry_pid_reuse_not_in_use`
- R4 登記不可讀／格式錯誤 → 不刪：`test_registry_unreadable_fails_closed`、`test_registry_malformed_fails_closed`
- R5 D-187 `environ`、`mem` 測試仍通過，既有斷言未改
- R6 登記 exe 在 TMP 內 → 不刪：`test_registry_live_ommd_exe_kept`
- R7（本輪）EnterWorktree 後登記 cwd 跟隨新目錄：`rewrite_entry_replaces_cwd_and_keeps_pid_start_and_exe`（單元）；執行期的接線由 `cwd_observer::set_current_dir` 的三處呼叫點保證，未做端對端實測。

## 提交
`git -C <worktree> log --oneline main..HEAD`：
- `ddb51dfbe` D-187: EnterWorktree／ExitWorktree／--worktree 改變目錄時更新 ommd 登記的 cwd；登記改寫失敗失敗關閉；補 swe-20262424 筆記
- `e1ea711e0` D-187: merge main（解決 docs/changelog.md 衝突）；補 swe-20262422 筆記
- `2628fc9c2`、`d730edd8c`、`aedb54e1b`、`7ebda6a2e`、`723db3470`、`8561fdffb`（前輪）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
