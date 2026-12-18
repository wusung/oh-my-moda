**Task ID:** SA-099
**PR:** #316 https://github.com/wusung/oh-my-moda/pull/316
**分支：** SA-099-swe-20261693
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-099-swe-20261693
**Head：** 29934dab971a8b4ee9b7473750e7d2a0a441e685
**標題：** CI lint 修正：將 /context 實作拆至獨立模組
**開立：** task_pr.py 2026-12-18 16:19:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-099
分支: SA-099-swe-20261693
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-099-swe-20261693/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-099-swe-20261704.md

git log --oneline main..HEAD:
29934dab9 SA-099: 拆 /context 實作至獨立模組，修 CI lint 違規（swe-20261704）

本次修正與原因：
PR #316 CI lint 失敗（run 50222479128，job=lint，handoff/SA-099-verify-fail.md：「CI FAIL 50222479128 job=lint」）。原因是 /context 的全部實作（const、struct、render、history 讀取等）直接寫進既有 slash_commands.rs，使該檔從 632 行膨脹到 1020 行，超過 module_lint FILE_MAX 800，判為新違規而擋下合入。

修法：將 /context 的 const/struct/render 等全部邏輯移至新檔 crates/oh-my-moda-agent/src/context_command.rs，slash_commands.rs 只保留 `crate::context_command::handle_context_command()` 的分派一行，並在 lib.rs 依字母序註冊 `pub mod context_command;`。slash_commands.rs 回到 634 行、context_command.rs 391 行，皆 ≤800；本機 module_lint `--base main` 回 MODULE-LINT OK；cargo check --workspace--tests 與 cargo test --workspace --no-fail-fast 皆通過。僅修本任務的問題（不實作退回檔未註明的其他任務條件）。

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/slash_commands.rs：移除 /context 實作，只保留分派呼叫與說明列（632 → 634 行）。
- crates/oh-my-moda-agent/src/context_command.rs（新）：承接 /context 的全部實作（391 行）。
- crates/oh-my-moda-agent/src/lib.rs：依字母序註冊 pub mod context_command。
- docs/notes/swe/SA-099.md（新）：swe 筆記（結果／根因／教訓）。

驗收條件（REQ-080 AC）：
- AC-080-01：/context 顯示含各類別百分比的網格，總合與「目前已用/上限」一致（誤差 <5%）。
- AC-080-02：列出消耗最高的項目；建議區含可執行動作（如 /compact）。
- AC-080-03：超限時輸出包含超出量與釋放空間的指令建議。
- AC-080-04：`ommd context all` 展開逐項明細（每個條目附 token 數）。
- AC-080-05：終端寬度 60 欄時降級為列表形式。

品質閘（本機已通過）：
- cargo check --workspace --tests：無 errors，無新增 warnings。
- cargo test --workspace --no-fail-fast：0 失敗（全部 pass）。
- module_lint --base main：MODULE-LINT OK（無新違規）。

PR 由 task_pr.py 開立，不直接執行 gh，不合併，不移除 worktree。

**已合入：** PR #316 e339783054280a54bdefe842b6a654dab45826c6（pr_merge.py）
