**Task ID:** SA-437
**PR:** #1218 https://github.com/wusung/oh-my-moda/pull/1218
**分支：** SA-437-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-437-swe-20262796
**Head：** b65bd97f4d03a11cd6b1f6e09e0a685d678cb32e
**標題：** 被擋的讀取不觸發權限 hook
**開立：** task_pr.py 2027-01-02 17:14:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-437：重推 PR #1218（合併 main 解衝突，d172 與 sa437 測試 GitHub QUICK PASS）

Task ID: SA-437
分支: SA-437-swe-20262796
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-437-swe-20262796
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-437-swe-20263115.md
退回檔: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-437-verify-fail.md（CI FAIL 35 d172_readonly_bash/d172_readonly_fuzz；PR #1218 與 main 衝突）

本次修正：
- `git merge main`（946c7959a4）進 SA-437-swe-20262796，解決 PR #1218 與 main 的衝突；衝突僅在 `oh-my-moda/crates/oh-my-moda-agent/src/loop_/block_gate.rs` 的 import 區，未改動 SA-437 邏輯（合併帶入的 main 檔不列入本次修正清單）。
- readonly 工作目錄邊界修正（531eabfb90，此前未過 CI）：`files.rs::path` 僅在 `block_reads || !plan_mode` 時強制「路徑必須在工作目錄內」；Manual/d172 預設模式下 `cat ../secret.txt`、`cat ~nobody/x`、`ls -R --time-style -I <O>`、`grep -r x --include=*.txt ..` 等讀取工作目錄外的命令回到拒絕；plan 模式下 `blockReadsOutsideWorkingDirectories` 未開啟時可放行。`readonly::check` 新增 `mode` 參數；`protected_paths.rs` 傳 `self.plan_mode.get()`，`allow.rs::is_read_only` 傳 `PermissionMode::Manual`。與 sa437_read_block 端到端測試並存。
- 筆記：docs/notes/swe/SA-437.md 補 `## 2027-01-02 swe-20263115`（結果／根因／教訓），與修正同一 commit。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-437-swe-20262796 log --oneline main..HEAD`:
b65bd97f4d SA-437: 合併 main 進 SA-437-swe-20262796，解 PR #1218 與 main 的衝突（block_gate.rs import 區）；readonly 工作目錄邊界修正已在 531eabfb90，d172 與 sa437 測試待 GitHub 驗證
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

驗收條件（來自 SA-437-merge-platform.md）：所有 sa437_ 整合測試 14 過 0 不過；d172_readonly_bash 與 d172_readonly_fuzz 回到 PASS；read block 的 KEY 與 readonly 判定在 plan mode 下正確。
本輪 GitHub 驗證（quick-test.yml，非合併判定）：d172_readonly_fuzz 12/12、d172_readonly_bash 10/10、sa437_read_block 14/14、block_gate 單元測試 7/7；oh-my-moda-config 與 oh-my-moda-agent `cargo check -p … --tests` 通過。

不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推進器之後會開 review tab 與合併。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
