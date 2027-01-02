**Task ID:** D-375
**PR:** #1189 https://github.com/wusung/oh-my-moda/pull/1189
**分支：** D-375-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792
**Head：** 865f78966aa2fe43c3bbf4d0e2b1f65ddce85035
**標題：** 回復 tests/it/main.rs sa384 模組登記，修正 module_lint FAIL 2
**開立：** task_pr.py 2027-01-02 00:45:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-375
**分支:** D-375-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-375-swe-20263007.md

本次修正（依 handoff/D-375-verify-fail.md 最新退回：CI FAIL run 53159426477 job=lint，head 4ec6e5493b）：

1. `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`：回復 `mod sa384_plugin_mcp;` 與 `mod sa384_plugin_mcp_policy;`（與 main 字母序對齊）。commit 9668b881e5 將 main 合進本分支解決 PR #1189 衝突時，以「本分支已刪除 plugin_mcp」為由將兩模組改成 `// sa384`；但 plugin_mcp 來源尚在（src/main.rs:34、src/tools.rs:53），兩測試檔與 main blob 相同，未登記導致 module_lint FAIL 2。不改行為、不改測試斷言。
2. 筆記 `docs/notes/swe/D-375.md` 增 `## 2027-01-02 swe-20263007`（結果／根因／教訓，引用退回檔原文）。

`git log --oneline main..HEAD`:
865f78966a D-375: 回復 tests/it/main.rs sa384 模組登記，修正 module_lint FAIL 2
4ec6e5493b Merge branch 'main' into D-375-swe-20262792
02a7b69dd2 D-375: write_over 參數 new 改名 content，replace_content 回滾行註明截短以 old.len() 為準（lead 判定：replace_content 缺陷為誤判）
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

驗收條件（來自 handoff/D-375-merge-platform.md）：
- oh-my-moda-config、oh-my-moda-agent、oh-my-moda-cli `cargo check --tests` 皆 QUICK PASS；module_lint.py MODULE-LINT OK（本次本地已確認 MODULE-LINT OK 1689）
- 四項「寫入失敗應保留原檔」測試在 GitHub quick-test QUICK PASS（swe-20263000 run 53159108744 已驗證；本次不改行為）
- `quick-test.py test oh-my-moda-cli` QUICK PASS（run 53166754443，已含 sa384 兩模組編譯與執行）
- PR #1189 與 main 可合併（main 為 HEAD 先祖，無衝突）

**已合入：** PR #1189 1b867013f150a3c5e2dea816a3abf0dfec8a8f62（pr_merge.py）
