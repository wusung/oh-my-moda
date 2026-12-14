**Task ID:** SA-242
**PR:** #120 https://github.com/wusung/oh-my-moda/pull/120
**分支：** SA-242-swe-20261319
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-242-swe-20261319
**Head：** 52052bae049c1e5edbe1a6b2aae39a9ff8f6b2d5
**標題：** SA-242 工具使用政策 (REQ-240)
**開立：** task_pr.py 2026-12-14 13:49:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-242
分支: SA-242-swe-20261319
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-242-swe-20261319/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-242-swe-20261327.md

git log --oneline main..HEAD:
52052bae Merge branch 'main' into SA-242-swe-20261319
a387c9d7 handoff: 自動提交 1 張交接單（pump 規則 11）
6ae92893 PR-126 MAIN-DIRECT-9fdbd92-fix: 合入收尾報告
e94112fb merge main into SA-242-swe-20261319 before task PR re-push
97fb87d5 SA-242: 修正 tool_usage_policy 單元測試大小寫斷言（cargo test 失敗）
33fe9c3b SA-242: 實作工具使用政策 (REQ-240)

改了哪些檔與原因:
- oh-my-moda/crates/oh-my-moda-agent/src/tool_usage_policy/tests.rs (改): FR-240-07 斷言 policy.contains("build") 與政策文本句首的 "Build, test, git…" 大小寫不符（Rust str::contains 區分大小寫），測試執行 panic，cargo test 退出碼 1；cargo build 不編譯 #[cfg(test)] 代碼，故僅 CI 測試 job 失敗。修為 policy.to_ascii_lowercase().contains("build")。
- oh-my-moda/docs/notes/swe/SA-242.md (新): swe-20261327 修正筆記（結果／根因／教訓，引用 handoff/SA-242-verify-fail.md 原文）。
- 已將 main 最新提交合入本分支（git merge main，未 rebase），避免 PR 合入衝突。

驗收條件 (REQ-240 AC): AC-240-01 讀取檔案→Read tool；AC-240-02 搜尋內容→Grep tool；AC-240-03 列出檔名→Glob tool；AC-240-04 寫入檔案→Write tool；AC-240-05 git init 允許 bash。NFR：系統提示詞僅提供指引，不攔截工具呼叫；適用於所有互動與非互動模式；現有 cargo test --workspace 不受影響。
本機不編譯、不跑 cargo test，由 GitHub Actions cargo test --workspace 判定。

**已合入：** PR #120 26b5750e4931d579e3c51b9ea8b012ec118b68ad（pr_merge.py）
