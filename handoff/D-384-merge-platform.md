**Task ID:** D-384
**PR:** #1193 https://github.com/wusung/oh-my-moda/pull/1193
**分支：** D-384-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-384-swe-20262796
**Head：** 327cd587280174deab05bb04f7a3b42eecd3e430
**標題：** 互動 plan 模式的 write/edit 改為詢問
**開立：** task_pr.py 2027-01-01 18:29:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-384：互動 plan 模式的 write/edit 改為詢問使用者（對齊 Claude Code）。lead 審查通過。

本次修正（swe-20262915）：修正 d176_exit_plan_interrupt 四項 CI 失敗（ctrl_c / esc × menu / feedback）。

Task ID：D-384
分支：D-384-swe-20262796
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-384-swe-20262796
本次修正與原因：wait_ask 僅等「❯ 1. Yes」出現；全螢幕 PTY 選單先以 Opening 狀態畫出（提示列空白、不接受輸入），此時送的 Ctrl+D 被 stdin_gate::menu 當成早期按鍵丟棄（D-300），write 不拒絕，stub.request(3) 30 秒逾時。改為等提示列就緒（MENU_HINT 或草稿提示）後再回答；文字端維持等 "Allow this action? [y/n]: "。修正與筆記在同一個 commit（cd46df3a0d），再與 main 合併解決 PR 與 main 的衝突（b78e001d90）。

驗收條件：d176_exit_plan_interrupt 四項測試通過（quick_test run 53105860678 QUICK PASS，5 passed，0 failed）。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-384-swe-20262796 log --oneline main..HEAD：
b78e001d90 D-384: 與 main 合併解決 PR #1193 衝突（tests/it/main.rs sa384 模組註冊）
cd46df3a0d D-384: d176 測試等待全螢幕 PTY 核准選單就緒後再回答
51413b4d91 Merge branch 'main' into D-384-swe-20262796
9191d37145 Merge branch 'TESTLIST-anchors' into D-384-swe-20262796
f5724b1edb Merge branch 'main' into D-384-swe-20262796
2d42ee422c D-384: d176 測試改為等待全螢幕 PTY 的核准選單，不再只等文字詢問
6d89887c27 D-384: 讓 d176_exit_plan_interrupt 測試回應 plan mode write 詢問
2ff5d69563 D-384: 文件補寫 -p 與遠端控制 write/edit 一律拒絕
cb6d4b9895 D-384: 修正 d384_ 測試拒絕按鍵參照 d314
6725ba69fc D-384: 互動 plan 模式的 write/edit 改為詢問使用者
07e207d154 TESTLIST: 測試清單加分隔行，避免各任務相鄰插入而衝突

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1193 d203a6a3f58d345101209d584330114541a5b850（pr_merge.py）
