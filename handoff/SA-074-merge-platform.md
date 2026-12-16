**Task ID:** SA-074
**PR:** #243 https://github.com/wusung/oh-my-moda/pull/243
**分支：** SA-074-swe-20261550
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20261550
**Head：** a9d95285bfa67f0863b95ac2d3185789ef0597a0
**標題：** Redo SA-074 --run 已於 main 完整，QA 失敗歸因部署版本過舊
**開立：** task_pr.py 2026-12-17 04:04:56（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-074
**分支:** SA-074-swe-20261550
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20261550
**派交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-074-swe-20261552.md

**純文件：** 是

**退回原因:** merge-guard FAIL（PR #243 head e2f75906）：`crates/` 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」（handoff/SA-074-verify-fail.md 重驗段落原文）。

**本次修正與原因:** 僅補 docs/notes/swe/SA-074.md 調查筆記，新增 `## 2026-12-17 swe-20261552` 節，記錄退回項目（引用 verify-fail 原文）、根因與教訓；未改動 `--run` 原始碼，該原始碼已完整於 main（c5fd89d7 實作、0536b3fe 模組化縮減至 module_lint 基準以下）。QA AC-016-01 失敗歸因已部署 ommd @ 78bf1e5c (0.6.0) 早於 `--run` 實作 commit，為部署版本過舊，非 source 缺陷；故不另增 crates/ 程式碼，部署落差由 platform 重新部署或 PM/Lead 判定。

**git log --oneline main..HEAD:**
a9d95285 SA-074: 補寫 swe-20261552 修正筆記；PR #243 為純文件任務，crates/ 無程式碼異動
e2f75906 SA-074: Redo 調查筆記--run 原始碼已完整於 main，QA AC-016-01 失敗歸因部署版本過舊

**驗收條件:** AC-016-01 `--run --print "test"` 原始碼邏輯正確（--run 實作已於 main），待 platform 以較新 commit 重新部署後 QA 重測即可通過；AC-016-02 未提供 `--run` 時維持單一指令行為，正常。
**本機驗證:** `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 全區 0 失敗（先前 d018_input_echo 單次全區並行失敗為偶發，重跑與單獨執行皆 0 失敗）。

**已合入：** PR #243 fb6c19db5c0fccf3cd4b65734d57f8c915885618（pr_merge.py）
