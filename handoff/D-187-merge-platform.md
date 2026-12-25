**Task ID:** D-187
**PR:** #804 https://github.com/wusung/oh-my-moda/pull/804
**分支：** D-187-swe-20262397
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262397
**Head：** d556a9766771c3cae424c14e262a2d92219ff797
**標題：** D-187: 子程序不得由 /proc 讀到 ommd 行程的金鑰
**開立：** task_pr.py 2026-12-25 09:08:38（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**大量刪除：** 否（功能改動；不含搬移）

**Task ID：** D-187　**分支：** D-187-swe-20262397　**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262397
**接續：** CI FAIL（run 51681551767，`sa050_restricted::ac050_05_settings_env_does_not_enable_restricted`）與前幾輪未解項目的處置。

## 本輪變更（ad1d714a6、5c52b9f9b、21e4930c1、d556a9766）
- **CI FAIL 根因**：與 main 合併後，main 的 `settings_env::apply` 把設定檔 `env` 寫入行程環境；`OMMD_RESTRICTED=1` 未在受保護清單，`env_enables` 讀到後啟用受限模式（工具清單缺 bash、webfetch）。本分支單獨跑全綠，失敗只在與 main 合併後的樹出現。
- **修正**：`settings_env/blocked.rs` 的 `OMMD` 清單加入 `RESTRICTED`（與既有 `CLAUDE_CODE_RESTRICTED` 一致）；新增單元測試 `restricted_variables_are_blocked_from_settings_env`。main 已有同一修正（435d2a2b2，PR #815），合併無衝突。
- **merge main**：三次合併至 06382ceb7（分支不 rebase）。

## 本機測試（HEAD d556a9766，已與 main 06382ceb7 合併）
- `cargo check --workspace --tests`：`CHECK_EXIT=0`
- `cargo test --workspace --no-fail-fast`：`TEST_EXIT=0`，passed=4661、failed=0；`ac050_05_settings_env_does_not_enable_restricted` 與 `restricted_variables_are_blocked_from_settings_env` 皆 ok
- `python3 scripts/py/module_lint.py`：MODULE-LINT OK 1033

## /proc 消費者盤點與處置
| 消費者 | 讀取對象 | 處置 |
|---|---|---|
| `scripts/py/tmp_gc.py` | cwd／exe／fd | 登記 cwd、exe 併入聯集；fd 不保護（已知限制，見下） |
| `scripts/wt-cleanup.sh` | cwd、exe | 登記 paths 併入 `PCWDS`；讀不到登記 → `--apply` 拒絕 |
| `crates/oh-my-moda-cli/src/commands/background/identity.rs` | 他行程 exe | 未改：讀不到即視為不同行程（安全側） |
| `scripts/py/wt_target_gc.py` | cwd | **未做**：lead 2026-12-24 裁決排除於本 PR，交 coordinator（GC-ommd-proc-hidden）。執行中 ommd 所在的 `oh-my-moda/target` 仍可被刪，待 lead 重裁定 |
| `scripts/py/wt_sweommd.py` | cwd／exe | **未做**：同上（lead 2026-12-24 排除），待 lead 重裁定 |
| `scripts/py/sandbox_gc.py` | cwd | **未做**：不在 lead 排除清單，但目錄在 `ommd-sandbox/`（非 TMP）；PM 2026-12-25 裁定不擴大保護到 TMP 以外，且無 lead 裁定，待 lead 裁定 |
| `scripts/pump.sh`、`scripts/cargo-limit.sh`、`scripts/py/regress_ctl.py` | cwd／fd／cmdline | 未改，未逐一判定對 ommd 行程的影響；待 lead 裁決 |

## 已知限制
- fd：ommd 以開啟檔案占用的 TMP 內 `ommd-*` 目錄，若 cwd 與 exe 都不在其內，閒置達 `TMP_GC_AGE`（預設 6 小時）後可被 `tmp_gc.py --apply` 刪除。依 PM 2026-12-25 裁定不做保護，已寫入 docs/usage.md 與 docs/changelog.md（D-187 段）。
- 登記在 SIGKILL、`process::exit` 時留下殘檔，由下次啟動的 `prune_stale` 清理；殘檔期間以 pid 存活與 pid_start 判定。
- enroll 失敗（已印警告）時無登記，清理腳本對該行程的 cwd 無保護；與 lead 裁決 2（寫入失敗只警告）一致。
- 兩套「使用中」機制並存（registry：本分支；proc_guard：main）。本 PR 採聯集（任一判為使用中即保留）。

## 驗收（R1–R7）
- R1 執行中不刪：`test_registry_live_ommd_cwd_kept`
- R2 無登記同舊行為：`test_no_registry_deletes_as_before`
- R3 pid_start 不符不視為使用中：`test_registry_pid_reuse_not_in_use`
- R4 登記不可讀／格式錯誤 → 不刪：`test_registry_unreadable_fails_closed`、`test_registry_malformed_fails_closed`
- R5 D-187 `environ`、`mem` 測試仍通過，既有斷言未改
- R6 登記 exe 在 TMP 內 → 不刪：`test_registry_live_ommd_exe_kept`
- R7 EnterWorktree 後登記 cwd 跟隨新目錄：`rewrite_entry_replaces_cwd_and_keeps_pid_start_and_exe`（單元）；執行期接線由 `cwd_observer::set_current_dir` 的三處呼叫點保證，未做端對端實測。

## 提交
`git -C <worktree> log --oneline main..HEAD`：
- `d556a9766` D-187: merge main（同步至 06382ceb7）
- `21e4930c1` D-187: merge main（同步至 1592a1345）
- `ad1d714a6` D-187: 設定檔 env 不得啟用受限模式（blocked 補 OMMD_RESTRICTED＋回歸測試）；補 swe-20262428 筆記
- `5c52b9f9b` D-187: merge main（同步 settings_env 等 main 新增改動）
- `ddb51dfbe`、`e1ea711e0`、`2628fc9c2`、`d730edd8c`、`aedb54e1b`、`7ebda6a2e`、`723db3470`、`8561fdffb`（前輪）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
