**Task ID:** SA-201
**PR:** #373 https://github.com/wusung/oh-my-moda/pull/373
**分支：** SA-201-swe-20261799
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261799
**Head：** dbc0473a46dfae1abfb6140230893f1c8b8ffcc0
**標題：** 修正預先輸入多行被誤併為貼上單元（d023 ac200_07、sa154 多行預輸入回歸）
**開立：** task_pr.py 2026-12-19 13:25:11（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-201（swe 實例 swe-20261808，分支 SA-201-swe-20261799，從最新 main 分出）
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261799/oh-my-moda
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-swe-20261808.md
退回檔: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-verify-fail.md（最新條目：PR #373 CI FAIL run 50445570402，head 822901931）
HEAD: dbc0473a4

本次修正：
- 恢復 stdin_pre_typed() 啟示法（D-018、FR-201-02、AC-201-01/05）：首個 prompt 前 stdin 已有資料者視為預先輸入，各行各自提交，不做貼上併入；唯 read_line 阻塞後到達的資料塊視為貼上爆發，續讀併為單一輸入單元。
- 保留 822901931 的貼上折疊修復：bracketed paste 完成後印出 [Pasted text #N +M lines] 佔位符（AC-201-01）；同一批 stdin 資料塊內多行合併為單一輸入單元（AC-201-05、FR-201-02）；ESC[201~ 無 \n 結尾時切換 cbreak mode 位元組級讀取（AC-201-01）。
- 將 stdin 可讀性探詢兩函式（stdin_has_buffered_data／stdin_pre_typed）移至 line_input.rs；interactive.rs 799 ≤ 800 行，module_lint OK 298。

原因：822901931 移除 stdin_pre_typed 後，drain_available_stdin 貪婪讀走預先輸入的多行並折疊為單一貼上單元，導致 d023::ac200_07 的 y 被預先消耗（權限 [y/n] 提示後 read_line 於空 stdin 阻塞至逾時）與 sa154::ac154_multi_line_pretype_in_order 兩行 2+3=? 被折疊成 1 次模型呼叫（預期 2 次）。

git log --oneline main..HEAD:
dbc0473a4 SA-201: 修正預先輸入多行被誤併為貼上單元（d023 ac200_07、sa154 多行預輸入回歸）
822901931 SA-201: 修正 paste collapsing AC-201-01/05（bracketed paste 佔位符與多行合併）

驗收條件：
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：sa201 4/4、d023 10/10（含 ac200_07）、sa154 7/7（含 ac154_multi_line_pretype_in_order）、d018 4/4，本機全綠；CI 仍為最終判定
- module_lint：OK 298

**已合入：** PR #373 021160249b2c78bf1fab2656144960b6142217e5（pr_merge.py）
