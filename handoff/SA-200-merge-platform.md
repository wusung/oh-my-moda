**Task ID:** SA-200
**PR:** #77 https://github.com/wusung/oh-my-moda/pull/77
**分支：** SA-200-swe-20261261
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-20261261
**Head：** 34e4bc6af5fc2d1b74f7a76a011ba98e6abbe6b3
**標題：** Redo：確認 AC-200-01 已修正，QA 失敗為端點 400 環境問題
**開立：** task_pr.py 2026-12-12 19:21:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-200
**分支：** SA-200-swe-20261261
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-20261261
**Head：** 34e4bc6a
**git log main..HEAD：**
34e4bc6a SA-200: module lint 修正，default.rs::run 回到基準 318 行
7e21e06a SA-200: 修正 d018 互動模式 PTY 測試：prompt 與啟動輸出未 flush
fa854c0b SA-200: Redo 確認 AC-200-01 已在 HEAD 修正；QA 失敗為端點 400 環境問題

**改動檔案與原因：**
- oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs：CI lint job（run 48965818456，module_lint）FAIL，因 default.rs::run 從基準 318 行長到 319 行（前述 PTY 修正多插了一行 `let strict_mcp_config = ...`）。移除該多餘綁定，將 `args.strict_mcp_config` 直接當引數傳入 interactive_loop，使 run() 回到 318 行 = 基準值；本地 module_lint 重驗為 MODULE-LINT OK 116。不動基準檔、不新增程式碼行、僅修本任務導致的 lint 違規。

**未做項目與原因：**
- 無（本 PR 僅消除 CI lint 違規；AC-200-01 等其餘驗收條件需端點 127.0.0.1:4000 正常運作，Lead 2026-12-12 已裁決為驗收環境問題而非實作缺陷，延到下一版，不在本 PR 實作）。

**驗收條件：**
- AC-200-08：cargo test --workspace 全綠（d018_input_echo 兩個測試由 CI 平台編譯執行；本機不執行 cargo，依 handoff 步驟 3）。
- merge-guard 與 CI lint：module_lint 本地已通過；其餘由 GitHub Actions 最終判定。
