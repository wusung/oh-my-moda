**Task ID:** D-375
**PR:** #1189 https://github.com/wusung/oh-my-moda/pull/1189
**分支：** D-375-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792
**Head：** c84d5d871471e7b8a2316f06c47dd5f045a8a38a
**標題：** 主機端改寫檔案後，執行中沙箱的保護不再消失
**開立：** task_pr.py 2027-01-01 10:46:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-375
**分支:** D-375-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792

本次修正：PR #1189 CI FAIL（run 53047619935）的 4 個「寫入失敗應保留原檔」既有測試失敗，分類為實作缺陷；另 PR #1189 與 main 衝結，無法合併，依 D-375-verify-fail.md「重驗」段落以 `git merge main` 解衝突，不 rebase；並補寫修正筆記 docs/notes/swe/D-375.md。

本次修正與原因：
- 原因：D-375 的 `in_place::overwrite` 原地寫入繞過了「暫存檔無法建立」的失敗情境（目錄唯讀、暫存路徑被目錄佔據），導致本該「寫入失敗→原檔不變」的情境錯誤地寫入成功。
- 已在 9908490ec2 修正 `crates/oh-my-moda-config/src/file_update/in_place.rs` 與 `crates/oh-my-moda-cli/src/commands/plugin/state.rs`；4 個測試 GitHub 重跑 QUICK PASS（run 53058645947 / 53058954730 / 53059351311 / 本機 claude_json 1 passed）。
- 本 commit c84d5d8714：以 `git merge main` 解 PR 與 main 的合併衝突（oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs 依字母序合併 d420_session_start_long、sa415_param_rules；未實作項保留位置佔位符），並補筆記 docs/notes/swe/D-375.md ## 2027-01-01 swe-20262867（結果、根因、教訓）。

驗收條件：
- d263_plugin_placeholders::update_version::failed_update_keeps_version_and_files：QUICK PASS（GitHub run 53058645947）
- d276_plugin_archive::failures::unwritable_registry_rolls_back：QUICK PASS（GitHub run 53058954730）
- sa344_purge_entries::a_failed_write_keeps_the_file：QUICK PASS（GitHub run 53059351311）
- ommd::commands::purge::claude_json::tests::failed_write_keeps_original：本機 cargo test --bin ommd 1 passed
- d375_in_place：QUICK PASS（GitHub run 53077486833，6 passed）
- cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-cli --tests：本機 QUICK PASS（c84d5d871）
- module_lint.py：MODULE-LINT OK 1678

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792 log --oneline main..HEAD`：
c84d5d8714 D-375: 與 main 合併解決 PR #1189 衝突，並補寫修正筆記
9908490ec2 D-375: 修正原地寫入在目錄唯讀與暫存檔被目錄佔據時仍寫入成功，導致 4 個「寫入失敗應保留原檔」測試失敗
235cd804df Merge branch 'TESTLIST-anchors' into D-375-swe-20262792
c51df8c3e3 Merge branch 'main' into D-375-swe-20262792
07e207d154 TESTLIST: 測試清單加分隔行，避免各任務相鄰插入而衝突
5a1f3a9ae6 Merge branch 'main' into D-375-swe-20262792
e9459c4eaa D-375: 原地覆寫改用共享鎖加記錄鎖，與沙箱佔位並存
31d4b9638b D-375: 佔位持有中儲存規則的重現測試
a6bdd62d1e D-375: mcp add 測試改用 local 範圍
49268d5f94 Merge branch 'main' into D-375-swe-20262792
fad21e53ba D-375: 沙箱寫入測試改由專案內腳本寫受保護檔案
af897d597e D-375: 保存修正前的重現腳本與輸出
d3a56ab718 D-375: 讀取方重讀、整合測試與使用說明
2b3756fec6 D-375: 憑證庫與其餘寫入點改為原地寫入
4c36a2861a D-375: 改寫受沙箱保護的設定檔改為原地寫入

🤖 Generated with [Claude Code](https://claude.com/claude-code)
