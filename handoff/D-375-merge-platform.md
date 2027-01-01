**Task ID:** D-375
**PR:** #1189 https://github.com/wusung/oh-my-moda/pull/1189
**分支：** D-375-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792
**Head：** eaeeec827fc6e6a95dc281d2b82944b49a18f9e7
**標題：** 與 main 合併解決 PR #1189 衝突，原地寫入安全修正
**開立：** task_pr.py 2027-01-01 20:40:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-375
**分支:** D-375-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-375-swe-20262983.md

ommd 改寫受保護或隱藏的檔案時直接寫入原檔，執行中沙箱命令的限制不會消失（安全修正，D-375 重推）。

本次修正（swe-20262983，依退回檔 handoff/D-375-verify-fail.md 與驗收單 handoff/D-375-merge-platform.md）：
- 將目前 main（a64d5dcdb0）合併進 D-375-swe-20262792，解決 PR #1189 與 main 的合併性阻礙（merge-guard 擋下）；自動合併未發生衝突，commit `eaeeec827f`。
- 筆記 `docs/notes/swe/D-375.md` 已含 2027-01-01 swe-20262983 條（結果／根因／教訓，引用退回檔原文）。
- 本分支已含 D-375 寫入失敗修正（`in_place::overwrite` 目錄唯讀檢查、`save_registry` 暫存檔被目錄佔據檢查）；未改動其他任務範圍。

`git log --oneline main..HEAD`:
eaeeec827f D-375: 將 main 合併進 D-375-swe-20262792，解決 PR #1189 與 main 的合併性阻礙
29d6eba03b D-375: 與 main 合併解決 PR #1189 合併衝突，修正後準備重推
9668b881e5 D-375: 將 main 合併進 D-375-swe-20262792，解決 PR #1189 衝突（tests/it/main.rs sa384：本分支已刪除 plugin_mcp，保持 sa384 為註解）
67e6da5885 D-375: 與 main 合併解決 PR #1189 衝突，並補寫修正筆記
cd841f994e Merge branch 'main' into D-375-swe-20262792
c84d5d8714 D-375: 與 main 合併解決 PR #1189 衝突，並補寫修正筆記
9908490ec2 D-375: 修正原地寫入在目錄唯讀與暫存檔被目錄佔據時仍寫入成功，導致 4 個「寫入失敗應保留原檔」測試失敗
235cd804df Merge branch 'TESTLIST-anchors' into D-375-swe-20262792
c51df8c3e3 Merge branch 'main' into D-375-swe-20262792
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

驗收條件：
- oh-my-moda-config、oh-my-moda-agent、oh-my-moda-cli `cargo check --tests` 皆 QUICK PASS local eaeeec827；module_lint.py MODULE-LINT OK 1686。
- 四項「寫入失敗應保留原檔」測試：d263_plugin_placeholders::update_version::failed_update_keeps_version_and_files、d276_plugin_archive::failures::unwritable_registry_rolls_back、sa344_purge_entries::a_failed_write_keeps_the_file 在 GitHub quick-test 均 QUICK PASS（head 29d6eba03b）；ommd::commands::purge::claude_json::tests::failed_write_keeps_original 走相同的 `in_place::overwrite` 目錄唯讀檢查（sa344 已驗證同機制；該測試位於 bin 目標，quick-test 僅提供 lib/it 目標，不另行執行）。
- PR #1189 與 main 可合併（main 已為 HEAD 先祖，無衝突）。
