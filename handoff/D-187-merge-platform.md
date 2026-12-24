**Task ID:** D-187
**PR:** #804 https://github.com/wusung/oh-my-moda/pull/804
**分支：** D-187-swe-20262397
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262397
**Head：** e1ea711e0ed461482374f0633d6cf4b46877579e
**標題：** D-187: 子程序不得由 /proc 讀到 ommd 行程的金鑰
**開立：** task_pr.py 2026-12-25 06:05:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**大量刪除：** 否（功能改動；含 merge main 的衝突解決，不含搬移）

**Task ID：** D-187　**分支：** D-187-swe-20262397　**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262397
**接續：** PR #804 與 main 衝突（head 2628fc9c2）；review FAIL（head 7ebda6a2e）中未處理項目逐條說明如下。

## 本輪變更
- `merge main`（e1ea711e0）：唯一衝突 `docs/changelog.md`，保留 main 的 v0.11.0-rc.3 段與本分支的「未發布（目標 v0.12.0）」D-187 段。程式碼未改。
- `docs/notes/swe/D-187.md`：swe-20262422 筆記。

## 本機測試（e1ea711e0，merge 後重跑）
- `cargo check --workspace --tests`：`CHECK_EXIT=0`
- `cargo test --workspace --no-fail-fast`：`TEST_EXIT=0`，passed=4585、failed=0
- `python3 -I -m unittest discover -s scripts/tests -p test_tmp_gc.py`：Ran 30，OK
- `bash scripts/tests/wt-cleanup-test.sh`：`WT-CLEANUP-TEST PASS 80`

## review 退回項目逐條處置（7ebda6a2e）
| 項目 | 處置 | 理由 |
|---|---|---|
| `scripts/py/wt_target_gc.py`（`--apply` 以 `shutil.rmtree` 刪 `oh-my-moda/target`） | **未做** | lead 2026-12-24 裁決排除於本 PR，交 coordinator（GC-ommd-proc-hidden）。**未解：執行中 ommd 所在目錄可被刪除，待 lead 重裁定** |
| `scripts/py/wt_sweommd.py`（`--apply` 以 `worktree remove --force`） | **未做** | 同上（lead 2026-12-24 排除，交 coordinator）。**未解，待 lead 重裁定** |
| `scripts/py/sandbox_gc.py`（`--apply` 以 `shutil.rmtree` 刪除） | **未做** | 不在 lead 2026-12-24 排除清單，但：(1) 目錄在 `ommd-sandbox/`，不在 TMP 內；PM 2026-12-25 裁定「不擴大保護範圍到其他 TMP 以外的目錄」；(2) 無 lead／PM 裁定。**未解，待 lead 裁定** |

## /proc 消費者盤點與處置
| 消費者 | 讀取對象 | 本 PR 處置 |
|---|---|---|
| `scripts/py/tmp_gc.py` | cwd／exe／fd | 已改：登記 cwd、exe 併入聯集；fd 不保護（已知限制）；main 的 proc_guard 保留 |
| `scripts/wt-cleanup.sh` | cwd | 已改：登記 paths 併入 `PCWDS`；讀不到登記 → `--apply` 拒絕 |
| `crates/oh-my-moda-cli/src/commands/background/identity.rs` | 他行程 exe | 未改：讀不到即視為不同行程（安全側） |
| `scripts/py/wt_target_gc.py` | cwd | 未改（見上表） |
| `scripts/py/sandbox_gc.py` | cwd | 未改（見上表） |
| `scripts/py/wt_sweommd.py` | cwd／exe | 未改（見上表） |
| `scripts/pump.sh`、`scripts/cargo-limit.sh`、`scripts/py/regress_ctl.py` | cwd／fd／cmdline | 未改，未逐一判定對 ommd 行程的影響；待 lead 裁決 |

## 驗收（R1–R6）
- R1 執行中不刪：`test_registry_live_ommd_cwd_kept`
- R2 無登記同舊行為：`test_no_registry_deletes_as_before`
- R3 pid_start 不符不視為使用中：`test_registry_pid_reuse_not_in_use`
- R4 登記不可讀／格式錯誤 → 不刪：`test_registry_unreadable_fails_closed`、`test_registry_malformed_fails_closed`
- R5 D-187 `environ`、`mem` 測試仍通過，既有斷言未改
- R6 登記 exe 在 TMP 內 → 不刪：`test_registry_live_ommd_exe_kept`
- 非阻擋項：`mount_check.rs` 版本註解與 PR 說明統一（無 5.13／5.14 殘留）；statx `ENOSYS` 已退回 `mount_by_handle`（`mount_check.rs` 第 93、127 行）。

## 已知限制
- fd：ommd 以開啟檔案占用的 TMP 內 `ommd-*` 目錄，若 cwd 與 exe 都不在其內，閒置達 `TMP_GC_AGE`（預設 6 小時）後可被 `tmp_gc.py --apply` 刪除。依 PM 2026-12-25 裁定不做保護，已寫入 docs/usage.md 與 docs/changelog.md（D-187 段）。
- 兩套「使用中」機制並存（registry：本分支；proc_guard：main）。本 PR 採聯集（任一判為使用中即保留）。

## 提交
`git -C <worktree> log --oneline main..HEAD`：
- `e1ea711e0` D-187: merge main（解決 docs/changelog.md 衝突）；補 swe-20262422 筆記
- `2628fc9c2` D-187: 補 swe-20262420 筆記
- `d730edd8c` D-187: merge main
- `aedb54e1b`、`7ebda6a2e`、`723db3470`、`8561fdffb`（前輪）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
