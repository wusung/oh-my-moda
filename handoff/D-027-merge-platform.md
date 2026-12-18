**Task ID:** D-027
**PR:** #307 https://github.com/wusung/oh-my-moda/pull/307
**分支：** D-027-swe-20261680
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-027-swe-20261680
**Head：** e835465ba3d87b975678fcd25dcc39fd9b23b6e0
**標題：** D-027: 修復 session/task 對應並解決 module_lint async_main 超標
**開立：** task_pr.py 2026-12-18 12:03:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-027: 修復 ommd session 與工作樹 task 對應，並解決 CI lint module_lint 超標

Task ID：D-027
分支：D-027-swe-20261680
工作樹：/home/ubuntu/Workspace/oh-my-moda-wt/D-027-swe-20261680
交接單：D-027-swe-20261691（推進器 swe-fix-start；PR #307 CI lint job=lint 失敗，修正後重推同一張 PR，重新 review）

本次修正與原因：
CI job=lint 由 module_lint 擋下：VIOLATION fn app.rs::async_main 600 > 基準 585；本分支亦曾將該 baseline 項從 571 調高為 585（基準檔調高亦為 FAIL）。
根因：前一輪把 require_task_match、filter_task_compatible_sessions、remote_control_suffix 三個輔助函式內聯進 async_main，使單一函式從 571 行增至 600 行。
修正：把三個函式還原為 async_main 外的輔助函式（行為與 main 版同等的 fail-closed session/task 驗證），async_main 回到 571 行；將 scripts/module-baseline.json 的 app.rs::async_main 從 585 下修回 571；補寫 docs/notes/swe/D-027.md 第 2026-12-18 swe-20261691 節（結果／根因／教訓）。三檔同一個 commit e835465ba，未碰其他任務。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-027-swe-20261680 log --oneline main..HEAD：
e835465ba D-027: 將 session/task 驗證輔助函式拆出 async_main，修正 module_lint async_main 超標
fd51440e1 D-027: 修正 session 與工作樹 task 對應邏輯並補充 fail-closed 語義
94e301a76 修復 SA-078 session/task 對應缺陷（D-027）

驗收條件：
- cargo check --workspace --tests：無 error
- cargo clippy --workspace：0 error（app.rs 無新訊息；warning 不阻擋 CI，且為預先存在）
- python3 -I scripts/py/module_lint.py --report 與 --base main：MODULE-LINT OK（async_main 571 與基準持平；baseline 未調高）
- cargo test --workspace --no-fail-fast：0 失敗（d018_input_echo 的 3 個 interactive pty/tty 測試因環境無終端，與本改動無關）

對照 Claude Code 行為：session 復用時驗證 task 與目前 cwd 相符，不符則拒絕跨任務復用（fail-closed，exit 2）。
