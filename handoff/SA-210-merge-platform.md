**Task ID:** SA-210
**PR:** #580 https://github.com/wusung/oh-my-moda/pull/580
**分支：** SA-210-swe-20262152
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262152
**Head：** d3e04db50fbc1fd14413486304b340fc067905cc
**標題：** SA-210 修互動佈局驗收腳本，補 sa210_pty.py 與固定底部區 AC-207-14 pty 實測
**開立：** task_pr.py 2026-12-21 23:55:56（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-210
**分支:** SA-210-swe-20262152
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262152/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-swe-20262152.md
**git log --oneline main..HEAD:**
d3e04db50 SA-210: 修互動佈局驗收腳本，補 sa210_pty.py 與固定底部區 AC-207-14 pty 實測
**改了哪些檔與原因:**
- tests/acceptance/sa210_pty.py（新增）：pty 輔助程式，供 SA-210.sh 以絕對路徑呼叫，不再依賴不存在的沙盒 `.sa210_pty.py`（這是驗收腳本從未實際執行的根本原因，見 handoff/SA-210-fixed-bar-user-report-lead.md 事實 #2）
- tests/acceptance/SA-210.sh（修改）：HELPER 指向 repo 內 sa210_pty.py；AC-207-14 從 skip 改為 pty 實測，確認輸出中同時出現分隔線 `────` 與輸入提示符 `> `（固定底部區結構）
**驗收條件:**
- AC-207-04 底部列：render.rs `fixed_bottom_status` 回傳 `⏵⏵ (shift+tab to cycle) esc to interrupt {N} agents`，見 crates/oh-my-moda-cli/tests/sa203_redo_status_mode.rs 單元測試
- AC-207-09 提示符：render.rs `input_prompt` 回傳 `> `
- AC-207-14 固定底部區結構：SA-210.sh #14 新增 pty 實測
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：3 個 `auth::tests::resolve_auth_source_*` 失敗為預先存在（環境變數 OMD_*/ANTHROPIC_* 與本任務無關），未引入新失敗
**附註:** 互動模式下模型端點 HTTP 400 (`model=moda`) 導致 AC-207-02/05/06/11 無法在本機 TTY 實測通過，為基礎設施問題（見 docs/notes/swe/SA-210.md 根因），非本輪 Rust 程式碼可單獨修復；驗收以已部署執行檔在沙盒實測為準。
**純文件：** 是

**已合入：** PR #580 d9dda5793f7efd3d2b9eec56894bdf85deb8e044（pr_merge.py）
