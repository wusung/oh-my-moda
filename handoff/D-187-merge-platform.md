**Task ID:** D-187
**PR:** #804 https://github.com/wusung/oh-my-moda/pull/804
**分支：** D-187-swe-20262397
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262397
**Head：** d730edd8ceaf616b245e049c609b965353aa408d
**標題：** D-187: 子程序不得由 /proc 讀到 ommd 行程的金鑰
**開立：** task_pr.py 2026-12-25 03:23:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**大量刪除：** 否（功能改動；含 merge main 的衝突解決，不含搬移）

**Task ID：** D-187　**分支：** D-187-swe-20262397　**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262397
**接續：** PR #804 review FAIL 兩輪（`handoff/D-187-verify-fail.md` 末段）。

## 本輪變更
- `scripts/py/tmp_gc.py`：`main` 版 `proc_guard`（讀不到 cwd／exe 的同使用者行程）與本分支的 ommd 登記（`ommd_active.py`）**聯集**判定使用中；登記讀取失敗 → 整輪 FAIL、不刪。`run()`／`pump()` 新增 `reg_fn` 注入。
- `scripts/wt-cleanup.sh`：保留登記 paths（FACT_ERR 失敗關閉）與 `proc_guard list` 的 UNKNOWN 稽核行。
- `scripts/tests/test_tmp_gc.py`：測試改為注入假登記（`reg_fn=lambda: []`），不讀真實登記；`refs_fn` 統一回傳 `(refs, unk)`。
- `docs/notes/swe/D-187.md`：swe-20262412 筆記。
- 合併 `main`（衝突僅 `tmp_gc.py`、`wt-cleanup.sh`，已如上解決）。

## 提交
`git -C <worktree> log --oneline main..HEAD`：
- `d730edd8c` D-187: merge main（tmp_gc／wt-cleanup 聯集 registry 與 proc_guard；測試改為注入登記）
- `aedb54e1b` D-187: 補 swe-20262412 筆記
- `7ebda6a2e`、`723db3470`、`8561fdffb`（前輪）

## 本機測試（commit 前，d730edd8c 之前）
- `cargo check --workspace --tests`：`CHECK_EXIT=0`
- `cargo test --workspace --no-fail-fast`：`TEST_EXIT=0`，passed=4546、failed=0
- `python3 -I -m unittest discover -s scripts/tests -p test_tmp_gc.py`：Ran 30，OK
- `bash scripts/tests/wt-cleanup-test.sh`：`WT-CLEANUP-TEST PASS 80`
- `python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'`：Ran 1449，failures=1：`test_pr_lib.WorkerEnv.test_spawned_child_env_has_no_pane_vars`。原因：測試子程序繼承 agent 工作階段環境變數，`review_merge_denied` 判為 agent 工作階段；`scripts/py/pr_lib.py` 與 main 相同（`git diff main` 為空），非本 PR 引入。

## 驗收（R1–R6）
- R1 執行中不刪：`test_registry_live_ommd_cwd_kept`
- R2 無登記同舊行為：`test_no_registry_deletes_as_before`
- R3 pid_start 不符不視為使用中：`test_registry_pid_reuse_not_in_use`
- R4 登記不可讀／格式錯誤 → 不刪：`test_registry_unreadable_fails_closed`、`test_registry_malformed_fails_closed`
- R5 D-187 `environ`、`mem` 測試仍通過，既有斷言未改
- R6 登記 exe 在 TMP 內 → 不刪：`test_registry_live_ommd_exe_kept`

## /proc 消費者盤點與處置
| 消費者 | 讀取對象 | 本 PR 處置 |
|---|---|---|
| `scripts/py/tmp_gc.py` | cwd／exe／fd | 已改：登記 cwd、exe 併入聯集；fd 不保護（已知限制）；main 的 proc_guard 保留 |
| `scripts/wt-cleanup.sh` | cwd | 已改：登記 paths 併入 `PCWDS`；讀不到登記 → `--apply` 拒絕 |
| `crates/oh-my-moda-cli/src/commands/background/identity.rs` | 他行程 exe | 未改：讀不到即視為不同行程（安全側） |
| `scripts/py/wt_target_gc.py`（`--apply` 以 `shutil.rmtree` 刪 `oh-my-moda/target`） | cwd | **未改**：依 lead 2026-12-24 裁決交 coordinator（GC-ommd-proc-hidden）。**未解：執行中 ommd 所在目錄可被刪除**，待 lead 重裁定 |
| `scripts/py/sandbox_gc.py`（`--apply` 以 `shutil.rmtree` 刪除） | cwd | **未改**：不在 lead 裁決清單內；review 7ebda6a2e 指出未處理，**待 lead 裁定** |
| `scripts/py/wt_sweommd.py`（`--apply` 以 `worktree remove --force`） | cwd／exe | **未改**：依 lead 2026-12-24 裁決交 coordinator。**未解：同上，待 lead 重裁定** |
| `scripts/pump.sh`、`scripts/cargo-limit.sh`、`scripts/py/regress_ctl.py` | cwd／fd／cmdline | 未改，未逐一判定對 ommd 行程的影響；待 lead 裁決 |

## 已知限制
- fd：ommd 以開啟檔案占用的 TMP 內 `ommd-*` 目錄，若 cwd 與 exe 都不在其內，閒置達 `TMP_GC_AGE`（預設 6 小時）後可被 `tmp_gc.py --apply` 刪除。依 PM 2026-12-25 裁定不做保護，已寫入 usage／changelog。
- 兩套「使用中」機制並存（registry：本分支；proc_guard：main）。本 PR 採聯集（任一判為使用中即保留），為保守解；是否保留雙軌待 lead 裁定。
- `process::exit` 與 SIGKILL 不刪登記，殘檔由下次啟動清理；腳本以 pid 存活與 pid_start 判定，殘檔不誤判為使用中。

## 範圍外（未做）
- 上列 `wt_target_gc.py`、`wt_sweommd.py`、`sandbox_gc.py` 的 `/proc` 判斷：未實作，理由見上表；未在舊核心（5.8–5.12）與 macOS 實跑。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
