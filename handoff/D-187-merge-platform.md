**Task ID:** D-187
**PR:** #804 https://github.com/wusung/oh-my-moda/pull/804
**分支：** D-187-swe-20262397
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262397
**Head：** 723db3470fc2f14c9529a25bfd96da78a945baf9
**標題：** D-187: 子程序不得由 /proc 讀到 ommd 行程的金鑰
**開立：** task_pr.py 2026-12-25 00:18:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
ommd 啟動子程序時已移除金鑰變數，但子程序仍可由 `/proc/<ommd 的 PID>/environ` 讀到。每個 ommd 行程於 `main` 第一行呼叫 `prctl(PR_SET_DUMPABLE, 0)`，核心因此拒絕其他行程讀取它的環境變數與記憶體。

本 PR 取代 #786（lead 裁決，不 force push、不改寫歷史）。#786 的 `9ef251149`、`d4936c89e` 包含對 `wt-cleanup.sh` `in_use()` 的 bash 改動，bash_lint 逐 commit 判為新增 bash 邏輯，無法以新增 commit 消除；本分支自 main 重做，不帶那兩個 commit 的 `in_use()` 改動。

**Task ID：** D-187　**分支：** D-187-swe-20262397　**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262397

## 提交
- `8561fdffb` D-187: 子程序不得由 /proc 讀到 ommd 行程的金鑰（D-187 基底，cherry-pick 自 f4980327c）
- `723db3470` D-187: 清理判斷改由 scripts/py/ommd_active.py 讀 ommd 登記，wt-cleanup 只呼叫

## 登記檔（lead 裁決，路徑不改）
- ommd 啟動時登記工作目錄於 `${XDG_STATE_HOME:-$HOME/.local/state}/oh-my-moda/active/<pid>`，內容 `<pid_start>\t<cwd>`。正常返回與 SIGTERM 刪除；啟動時清除已死 pid 或 pid_start 不符的殘檔。寫入失敗只印一行警告。
- `scripts/py/ommd_active.py`：pid 存活且 pid_start 相符才視為使用中；登記目錄不存在＝沒有登記；讀不到或格式錯誤 → 非零退出，呼叫端不刪。
- `scripts/py/tmp_gc.py` 直接 import 同一模組。
- `scripts/wt-cleanup.sh`：只新增 `SELF_DIR` 一行與一行 `python3 -I .../ommd_active.py cwds`（併入 `PCWDS`，失敗寫入 `FACT_ERR`，`--apply` 拒絕）。`in_use()` 維持 main 原文。

## 修改的既有測試檔（HOME 快照，窄排除）
- `d141_sandbox_settings.rs`：快照略過 `.local/state/oh-my-moda/active`；祖先目錄 `.local`、`.local/state`、`.local/state/oh-my-moda` 只略過目錄項本身，仍遞迴比對。理由：ommd 啟動會建立登記目錄，原斷言「失敗命令不改 HOME」會誤判。
- `d235_worktree_state.rs`：`l9_session_id_cannot_name_another_file` 斷言由「`home/.local/state` 不存在」改為「`home/.local/state/ommd` 不存在」。此處比原斷言窄，lead 請確認。
- `d267_plugin_init.rs`：`snapshot` 的 `walk` 採用與 d141 相同規則。

## 驗收（R1–R5）
- R1 執行中不刪：`test_tmp_gc.py::test_registry_live_ommd_cwd_kept`；`wt-cleanup-test.sh` 的「登記存活 → late1 ACTIVE」「登記存活時 --apply 不刪」。
- R2 無 ommd 行程同舊行為：`test_no_registry_deletes_as_before`；刪除登記後 late1 回到 MERGED。
- R3 pid_start 不符不視為使用中：`test_registry_pid_reuse_not_in_use`；`wt-cleanup-test.sh`「pid_start 不符」。
- R4 登記目錄不可讀／格式錯誤 → 不刪：`test_registry_unreadable_fails_closed`、`test_registry_malformed_fails_closed`；`wt-cleanup-test.sh`「登記目錄不可讀」「登記格式錯誤」。
- R5 D-187 `environ`、`mem` 測試仍通過，既有斷言未改。
- 測試使用假 /proc（`OMMD_ACTIVE_PROC`）與暫存 HOME，不讀真實行程，不執行真實刪除。

## 測試（本機，commit 前）
- `cargo check --workspace --tests`：`CHECK_EXIT=0`。
- `cargo test --workspace --no-fail-fast`：`EXIT=0`，passed=4510、failed=0。
- `bash scripts/tests/wt-cleanup-test.sh`：`WT-CLEANUP-TEST PASS 77`。
- `python3 -I -m unittest discover -s scripts/tests -p 'test_tmp_gc.py'`：OK。
- `bash_lint.py <merge-base> HEAD`：`BASH-LINT OK 2`。

## 已知限制
- `process::exit` 與 SIGKILL 不刪登記，殘檔由下次啟動清理；腳本以 pid 存活與 pid_start 判定，殘檔不會誤判為使用中。
- `wt_sweommd.py`、`wt_target_gc.py`、`park_wait.py` 的 `/proc` 讀取不在本 PR，已依 GC-ommd-proc-hidden 交 coordinator。
- 未在舊核心（5.8–5.12）與 macOS 實跑；statx ENOSYS 退回只靠讀碼驗證。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
