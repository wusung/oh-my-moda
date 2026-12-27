**Task ID:** D-205
**PR:** #900 https://github.com/wusung/oh-my-moda/pull/900
**分支：** D-205-swe-20262525
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-20262525
**Head：** 0ed3886f0a87b0cbafba41e11e5fe8147a691e2c
**標題：** 對話內容被移除時顯示提示（預算截斷與自動壓縮）
**開立：** task_pr.py 2026-12-27 14:03:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-205：對話內容被移除時顯示提示（預算截斷與自動壓縮）

範圍（僅補提示，不改移除行為；根本修正歸 SA-347/v0.12.0）：
(1) 恢復時因預算移除訊息，說明移除幾則、約多少 token，並提示可用 OMMD_HISTORY_BUDGET 調高；
(2) 自動壓縮移除訊息時，說明移除幾則且沒有保留摘要。
互動模式顯示在對話區（stdout），`-p` 寫到 stderr，stdout 與結束碼不變；不印出對話內容。
(3) docs/usage.md 說明兩個門檻與調整方式。

變更檔案：
- oh-my-moda/crates/oh-my-moda-agent/src/agent.rs：新增 history_budget_notice_shown AtomicBool 欄位（每次恢復只顯示一次）
- oh-my-moda/crates/oh-my-moda-agent/src/agent/history_injection.rs：預算截斷時印 stderr/stdout 提示
- oh-my-moda/crates/oh-my-moda-agent/src/autocompact.rs：自動壓縮時印 stderr/stdout 提示
- oh-my-moda/crates/oh-my-moda-agent/src/agent/history_injection/tests.rs：新單元測試
- oh-my-moda/crates/oh-my-moda-agent/src/autocompact/tests.rs：新單元測試 autocompact_removed_count_and_tokens
- oh-my-moda/crates/oh-my-moda-cli/tests/resume.rs：新增 D-205 stderr 斷言
- oh-my-moda/docs/usage.md：新增「對話內容移除提示（D-205）」一節
- docs/notes/swe/D-205.md：做法與測試結果

測試結果：
- cargo test -p oh-my-moda-agent --lib history_injection：3 passed
- cargo test -p oh-my-moda-agent --lib autocompact：20 passed
- cargo test -p oh-my-moda-cli --test resume：17 passed
- cargo check --workspace --tests：通過
- python3 -I scripts/py/module_lint.py：MODULE-LINT OK 1107（baseline 未變）

驗收：
- 互動與 -p 各測恢復截斷與自動壓縮，都有提示且則數正確；沒有移除時不提示；恢復截斷每次恢復只提示一次（以 AtomicBool 保證）。

TASKPR OPEN

**已合入：** PR #900 27463ccc0584797740218ad392f0b057c2307d0e（pr_merge.py）
