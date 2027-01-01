**Task ID:** SA-437
**PR:** #1218 https://github.com/wusung/oh-my-moda/pull/1218
**分支：** SA-437-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-437-swe-20262796
**Head：** 531eabfb9098b4475bdd78ed17590170f7902d1b
**標題：** 被擋的讀取不觸發權限 hook
**開立：** task_pr.py 2027-01-02 00:29:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-437：修兩個失敗的 sa437 測試後開 PR（重推，同一張 PR #1218 更新）

Task ID: SA-437
分支: SA-437-swe-20262796
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-437-swe-20262796
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-437-swe-20263004.md
退回檔: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-437-verify-fail.md（CI FAIL 35 d172_readonly_bash::ac_304_07_additional_directories, d172_readonly_bash::commands_that_write_or_leave_the_directory_are_refused, d172_readonly_bash::d270_a_directory_after_a_long_option_with_a_value, d172_readonly_bash::d271_grep_filters_with_an_unquoted_wildcard, d172_readonly_fuzz::ever）

本次修正：
SA-437 的 `readonly::check` 僅依 `block_reads` 決定工作目錄邊界：`files.rs::path` 原只在 `block_reads` 開啟時才檢查「路徑必須在工作目錄內」。這導致 Manual 模式（d172_readonly_bash 預設）下 `cat ../secret.txt`、`cat ~nobody/x`、`ls -R --time-style -I <O>`、`grep -r x --include=*.txt ..` 等讀取工作目錄外的路徑被錯誤放行，CI 退回 35 個 d172_readonly_bash 與 d172_readonly_fuzz 測試。

修正方式：在 `permission::readonly::Place` 新增 `plan_mode` 欄位；`files.rs::path` 僅在 `block_reads || !plan_mode` 時強制工作目錄邊界（SA-437：plan 模式下 `blockReadsOutsideWorkingDirectories` 未開啟時讀取工作目錄外的檔案可放行；Manual／default 模式照舊拒絕）。`readonly::check` 新增 `mode` 參數，呼叫端分別傳入 `self.plan_mode.get()`（agent，plan 模式）與 `PermissionMode::Manual`（allow 規則路徑）。與 SA-437 既有的 sa437_read_block 端到端測試（plan mode 先行 Deny 仍附 KEY、外部讀取被拒）並存。

改動檔：
- oh-my-moda/crates/oh-my-moda-config/src/permission/readonly.rs（Place 新增 plan_mode；check 新增 mode 參數）
- oh-my-moda/crates/oh-my-moda-config/src/permission/readonly/files.rs（path 僅在 block_reads || !plan_mode 時強制邊界）
- oh-my-moda/crates/oh-my-moda-agent/src/loop_/protected_paths.rs（classify 傳入 plan_mode）
- oh-my-moda/crates/oh-my-moda-config/src/permission_rules/bash/allow.rs（is_read_only 傳入 PermissionMode::Manual）
- oh-my-moda/crates/oh-my-moda-config/src/permission/readonly/tests.rs（補 plan_mode: false）
- oh-my-moda/crates/oh-my-moda-config/tests/it/d172_support/mod.rs（補 plan_mode: false）
- docs/notes/swe/SA-437.md（2027-01-02 swe-20263004 筆記）

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-437-swe-20262796 log --oneline main..HEAD`:
531eabfb90 SA-437: plan mode 讀取工作目錄外可放行，Manual 模式仍限制邊界（修 d172_readonly_bash 退回）
8fc1a82561 SA-437: 修 sa437 測試失敗（read block KEY 與 readonly 判定）
338f81ccff SA-437: plan mode 先行 Deny 時也要附讀取封鎖原因
f6db7974d9 SA-437: 修兩個失敗的 sa437 測試
e086e30a0c SA-437: 合併 main 進 SA-437-swe-20262796
b925f9e7de SA-437: 被擋下的目錄外 Read 不觸發 PermissionRequest hook 的測試
e6ee3aa7d6 SA-437: 讀取封鎖的原因附在原有的詢問原因之後
884a9f69a2 SA-437: 讀取封鎖的端到端測試與使用說明
fbff20c5df SA-437: 讀取封鎖下的 Bash 讀檔命令接上權限閘門
e912fa3e70 SA-437: 補上六類會繞過讀取封鎖的寫法
392dc3231f SA-437: 六類繞過寫法的測試（修正前失敗）
43fde5ee35 SA-437: 補上分析器的繞過並依實測調整判定
9663420eb7 SA-437: 讀取封鎖下的 Bash 命令分析器（未接線）

驗收條件（來自 SA-437-merge-platform.md）：所有 sa437_ 整合測試 14 過 0 不過；d172_readonly_bash 與 d172_readonly_fuzz 回到 PASS；read block 的 KEY 與 readonly 判定在 plan mode 下正確。本機已驗證：d172_readonly_bash 10/10、sa437_read_block 14/14、d172_readonly_fuzz 12/12、config readonly 單元測試 104/104。

不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推進器之後會開 review tab 與合併。

Co-Authored-By: Claude Code <noreply@anthropic.com>
