**Task ID:** D-187
**PR:** #804 https://github.com/wusung/oh-my-moda/pull/804
**分支：** D-187-swe-20262397
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262397
**Head：** 7ebda6a2e8298b0f469fe78f5a395264f0020e5d
**標題：** D-187: 子程序不得由 /proc 讀到 ommd 行程的金鑰
**開立：** task_pr.py 2026-12-25 01:32:43（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**大量刪除：** 否（本次修正為功能改動：登記加寫 exe 列、清理腳本讀取 exe；不含搬移）

**Task ID：** D-187　**分支：** D-187-swe-20262397　**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262397
**接續：** PR #804 review FAIL（`handoff/D-187-verify-fail.md` 末段）：登記只寫 cwd，exe／fd 占用的 TMP 目錄不受保護。本輪依 PM 2026-12-25 裁定修正 exe；fd 不做保護，列為已知限制。

## 本次修正（commit `7ebda6a2e`）
- `active_registry.rs`：登記檔改兩列，同一 `pid_start`：第一列 cwd、第二列 exe（`current_exe()`）。
- `scripts/py/ommd_active.py`：讀多列；同檔 `pid_start` 不一致、列格式錯誤 → 退出碼 1（失敗關閉）；子命令 `cwds` 改為 `paths`。
- `scripts/py/tmp_gc.py`、`scripts/wt-cleanup.sh`：使用中判斷同時納入登記的 cwd 與 exe。
- `scripts/tests/test_tmp_gc.py`：新增 R6（登記 exe 在 TMP 內、pid 存活、pid_start 相符 → 目錄不刪）。
- `docs/usage.md`、`docs/changelog.md`：fd 已知限制（文字依 PM 裁定）。
- `docs/notes/swe/D-187.md`：swe-20262409 筆記。

## 提交
`git -C <worktree> log --oneline main..HEAD`：
- `7ebda6a2e` D-187: 登記加寫 exe 列，清理判斷同時讀 cwd 與 exe；補 R6 測試與 fd 已知限制
- `723db3470` D-187: 清理判斷改由 scripts/py/ommd_active.py 讀 ommd 登記，wt-cleanup 只呼叫
- `8561fdffb` D-187: 子程序不得由 /proc 讀到 ommd 行程的金鑰

## 驗收（R1–R6）
- R1 執行中不刪：`test_registry_live_ommd_cwd_kept`
- R2 無登記同舊行為：`test_no_registry_deletes_as_before`
- R3 pid_start 不符不視為使用中：`test_registry_pid_reuse_not_in_use`
- R4 登記不可讀／格式錯誤 → 不刪：`test_registry_unreadable_fails_closed`、`test_registry_malformed_fails_closed`
- R5 D-187 `environ`、`mem` 測試仍通過，既有斷言未改
- R6 登記 exe 在 TMP 內 → 不刪：`test_registry_live_ommd_exe_kept`

## 本機測試（commit 前）
- `cargo check --workspace --tests`：`CHECK_EXIT=0`
- `cargo test --workspace --no-fail-fast`：`EXIT=0`，passed=4510、failed=0
- `python3 -I -m unittest discover -s scripts/tests -p 'test_tmp_gc.py'`：Ran 23 tests，OK
- `bash scripts/tests/wt-cleanup-test.sh`：`WT-CLEANUP-TEST PASS 77`
- `bash_lint.py <merge-base> HEAD`：`BASH-LINT OK 2`
- `module_lint.py`：`MODULE-LINT OK 1024`

## /proc 消費者盤點（`rg '/proc' scripts crates`）與處置
| 消費者 | 讀取對象 | 本 PR 處置 |
|---|---|---|
| `scripts/py/tmp_gc.py` | cwd／exe／fd | 已改：登記的 cwd、exe 併入；fd 不保護（已知限制）；`/proc` 可讀時照舊 |
| `scripts/wt-cleanup.sh` | cwd | 已改：`PCWDS` 併入登記 paths；讀不到登記 → FACT_ERR，`--apply` 拒絕 |
| `crates/.../commands/background/identity.rs` | 他行程 exe | 未改：讀不到 exe 即視為不同行程（安全側），僅更新註解 |
| `scripts/py/sandbox_gc.py`（`S.proc_cwds`） | 行程 cwd | 未改，不在本 PR 範圍；ommd 的 cwd 讀不到，**未處理，待 lead 裁決是否併入** |
| `scripts/py/wt_sweommd.py`、`wt_target_gc.py`、`park_wait.py` | cwd／exe | 未改，依 GC-ommd-proc-hidden 交 coordinator |
| `scripts/pump.sh`（cargo 行程 cwd）、`scripts/cargo-limit.sh`（fd）、`scripts/py/regress_ctl.py`（cmdline） | cwd／fd／cmdline | 未改，未逐一判定對 ommd 行程的影響；**待 lead 裁決** |

## 已知限制
- fd：ommd 以開啟檔案占用的 TMP 內 `ommd-*` 目錄，若 cwd 與 exe 都不在其內，閒置達 `TMP_GC_AGE`（預設 6 小時）後可被 `tmp_gc.py --apply` 刪除。依 PM 裁定不做保護，已寫入 usage／changelog。
- `process::exit` 與 SIGKILL 不刪登記，殘檔由下次啟動清理；腳本以 pid 存活與 pid_start 判定，殘檔不誤判為使用中。
- 非阻擋項（#786 審查）：`mount_check.rs` statx ENOSYS 已退回 `mount_by_handle`（HEAD 已含，`mount_check.rs:93`、`:127`）；版本註解 5.13 與 PR 說明一致。

## 範圍外（未做）
- 無退回項目註明「屬其他任務／阻塞於其他 REQ」而需排除。
- 未在舊核心（5.8–5.12）與 macOS 實跑。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
