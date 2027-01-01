**Task ID:** D-375
**PR:** #1189 https://github.com/wusung/oh-my-moda/pull/1189
**分支：** D-375-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792
**Head：** 9668b881e5f21fa14d6063710fa5e6d2f5f1dfaf
**標題：** 與 main 合併解決 PR #1189 衝突，原地寫入安全修正
**開立：** task_pr.py 2027-01-01 19:17:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-375
**分支:** D-375-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-375-swe-20262960.md

本次重推（swe-20262960）：將 main 合併進任務分支，解決 PR #1189 與 main 的合併衝突（`git merge main`，不 rebase／force；衝突於 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 的 sa384 區塊：本分支已刪除 plugin_mcp，保持 sa384 為註解），並與 D-375 寫入失敗修正同一個 commit 補寫 2027-01-01 swe-20262960 修正筆記。

修正內容（已在本分支，先前於 run 53047619935 的舊 head 235cd804df 上 CI 失敗的 4 項）：
- `oh-my-moda/crates/oh-my-moda-config/src/file_update/in_place.rs`：`overwrite` 寫入前檢查目標檔所在目錄是否可寫，目錄唯讀時回報錯誤，保留「寫入失敗→原檔不變」。
- `oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/state.rs`：`save_registry` 在 `registry.json.tmp` 被目錄佔據時直接回報錯誤，不誤判為寫入成功。

`git log --oneline main..HEAD`:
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
- `oh-my-moda-config`、`oh-my-moda-agent`、`oh-my-moda-cli` `cargo check --tests` 通過（QUICK PASS local 9668b881e）；`module_lint.py` 由 CI 校驗。
- 三項 quick-test QUICK PASS：`d263_plugin_placeholders::update_version::failed_update_keeps_version_and_files`（run 53129976333）、`d276_plugin_archive::failures::unwritable_registry_rolls_back`（run 53130238841）、`sa344_purge_entries::a_failed_write_keeps_the_file`（run 53130485015）；`ommd::commands::purge::claude_json::tests::failed_write_keeps_original` 與 `sa344` 走相同的 `in_place::overwrite` 目錄唯讀檢查，`d375_` 沙箱案例由 PR CI（ci.yml，有 bwrap）執行。
- PR #1189 與 main 可合併（衝突已解決，本次合併 commit 9668b881e5）。
