**Task ID:** SA-093
**PR:** #349 https://github.com/wusung/oh-my-moda/pull/349
**分支：** SA-093-swe-20261763
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20261763
**Head：** 18567b3b301245b789af1a23aac49b5d6d016b6e
**標題：** SA-093: 實作沙箱不可用降級與 failIfUnavailable 分支（REQ-073）
**開立：** task_pr.py 2026-12-19 02:14:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-093
**分支:** SA-093-swe-20261763
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20261763/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-093-swe-20261763.md
**git log main..HEAD:**
18567b3b3 SA-093: 實作沙箱不可用降級與 failIfUnavailable 分支（REQ-073）

**本次修正與原因：**
依 PM 2026-12-19 01:18:45 需求釐清（REQ-073-sandbox.md commit ead7a9a8e），實作沙箱不可用降級策略：
1. 新增 SandboxSettings.os_sandbox_available 欄位（非設定檔，由 ommd 啟動路徑偵測寫入）；probe_sandbox_availability 僅檢查 bwrap/socat 可執行檔存在性，不 spawn 子行程（避免在測試/非互動環境側攝 stdio，導致 sa201 貼上輸入中斷）。
2. 啟動路徑（setup.rs::load_settings）不可用時輸出 "ommd has NO sandbox and NO path isolation" 降級警告並以無沙箱運行（FR-073-08、AC-073-08）；failIfUnavailable=true 時由 bash_deny_reason 拒絕所有 shell 命令並輸出含設定鍵的明確錯誤（AC-073-04、NFR-073-04）。
3. AC-073-08 啟動警告字串 SANDBOX_UNAVAILABLE_NOTICE 可測試（斷言含 "NO sandbox and NO path isolation"）。
4. 補單元測試 4 項：降級不拒絕、failIfUnavailable 一律拒絕、failIfUnavailable 但可用仍套規則、警告字串可測試。

未做：不修改 AC-073-01～07 驗收條件內容；不變更 REQ-073-sandbox.md（SA 已 commit 修訂）。

**驗收條件（REQ-073，釐清後降級策略為準）：**
- 本機 cargo check --workspace --tests：EXIT=0
- 本機 cargo test --workspace --no-fail-fast：TEST_EXIT=0（0 失敗）
- scripts/py/module_lint.py：MODULE-LINT OK，未引入新違規
- commit 訊息含 SA-093，結尾 Co-Authored-By: Claude Code

**已合入：** PR #349 f180828d14e657bb6a2a3be4b011a336e49d1b8a（pr_merge.py）
