**Task ID:** D-353
**PR:** #1187 https://github.com/wusung/oh-my-moda/pull/1187
**分支：** D-353-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-353-swe-20262792
**Head：** f8d45e0b0f446d2e0aed0c1ac35a3683288ab030
**標題：** D-353、D-345：修正與 main 的合併衝突（stop hook stderr 只印一次、--bare 套用所選代理提示）
**開立：** task_pr.py 2027-01-01 09:51:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-353、D-345
**分支:** D-353-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-353-swe-20262792
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-353-swe-20262852.md

**本次修正與原因：** PR #1187 頭分支與 main 衝突（D-353-verify-fail.md：退回原因「衝突」，GitHub 無法合併），故於 worktree 內 `git merge main` 解衝突，並重推同一張 PR 更新頭分支。主分支在第一次合併後又有新提交，第二次 `git merge main` 已把 main 最新內容併入（無衝突，自動提交 f8d45e0b0f）。僅 tests/it/main.rs 曾發生衝突：採分支版本，保留 d420／sa415 等測試清單錨點（同名測試檔在分支上已刪除，不加入 mod，避免編譯錯誤）；未改動 D-353／D-345 行為。
- D-353：stop hook 失敗摘要（format_hook_failure 已含 stderr）不再重複印一次 stderr（oh-my-moda-hooks loop_/stop_hook.rs failed()）。
- D-345：`--bare` 套用所選代理的系統提示（oh-my-moda-agent agent/system_prompt_bare.rs；無 --agent 時行為不變）。
- 補交修正筆記 docs/notes/swe/D-353.md `## 2027-01-01 swe-20262852` 節（結果／根因／教訓，僅寫事實）。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-353-swe-20262792 log --oneline main..HEAD`:

f8d45e0b0f Merge branch 'main' into D-353-swe-20262792
d8b7652305 D-353: 合入 main，解決 PR #1187 與 main 的合併衝突
b663d6ddb2 D-353: 記錄 PR #1187 與 main 合併衝突的修正筆記
34815ef724 Merge branch 'TESTLIST-anchors' into D-353-swe-20262792
6cfa5a0bb1 Merge branch 'main' into D-353-swe-20262792
07e207d154 TESTLIST: 測試清單加分隔行，避免各任務相鄰插入而衝突
78e92170c3 D-345: --bare 下套用 --agent 的系統提示
dc2298c94d D-353: Stop hook 警告的 stderr 只印一次

**驗收條件：**
- PR #1187 與 main 能合併（merge-guard、CI、review 皆通過；合併由推進器以 pr-merge.sh 執行，本任務不自行合併）。
- oh-my-moda-cli `d353_`：1 項通過（GitHub quick-test run 53071030564）；`d345_`：2 項通過（run 53071350966），與原 CI 記錄（D-353-merge-platform.md）一致。
- 本機 `cargo check --tests`：oh-my-moda-cli、oh-my-moda-hooks、oh-my-moda-agent 均 QUICK PASS local。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
