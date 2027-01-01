**Task ID:** D-375
**PR:** #1189 https://github.com/wusung/oh-my-moda/pull/1189
**分支：** D-375-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792
**Head：** 4ec6e5493b08849edbd50b5a893e67e552f7ef42
**標題：** 與 main 合併解決 PR #1189 衝突，原地寫入安全修正
**開立：** task_pr.py 2027-01-01 23:33:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-375
**分支:** D-375-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-375-swe-20263000.md

本次修正（依退回檔 handoff/D-375-verify-fail.md 與驗收單 handoff/D-375-merge-platform.md，lead 判定：兩次 review 的 replace_content 缺陷為誤判）：

1. `oh-my-moda/crates/oh-my-moda-config/src/file_update/in_place.rs`：`write_over` 參數 `new` 改名 `content`（不改行為）；`replace_content` 回滾行註明「第二個參數只是補齊長度，截短以 old.len() 為準」。筆記 `docs/notes/swe/D-375.md` 增 `## 2027-01-01 swe-20263000` 條（結果／根因／教訓，引用退回檔原文）。
2. 併入最新 main（`git merge main`，無衝突），解決 PR #1189 與 main 的合併性阻礙。

lead 判定說明：review agent 所指 `replace_content` 回滾缺陷為誤判——`write_over(file, new.len().max(old.len()), old)` 中 `truncate(new.len())` 的 `new` 即 `old`，會截到舊長度；已於 quick-test run 53157815262 13 passed 驗證。本次重推僅做參數改名與加註解，不改行為、不改測試斷言。

`git log --oneline main..HEAD`:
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
- oh-my-moda-config、oh-my-moda-agent、oh-my-moda-cli `cargo check --tests` 皆 QUICK PASS；module_lint.py MODULE-LINT OK
- 四項「寫入失敗應保留原檔」測試在 GitHub quick-test QUICK PASS；本次快速測試 oh-my-moda-config --lib in_place：13 passed（run 53159108744，QUICK PASS）
- PR #1189 與 main 可合併（main 已為 HEAD 先祖，無衝突）

本輪結束：不合併、不移除 worktree、不直接執行 gh，推進器之後會關本 tab。
