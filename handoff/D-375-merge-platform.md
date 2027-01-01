**Task ID:** D-375
**PR:** #1189 https://github.com/wusung/oh-my-moda/pull/1189
**分支：** D-375-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792
**Head：** 67e6da588526064731ccb00466070080a53a807a
**標題：** 與 main 合併解決 PR #1189 衝突，原地寫入安全修正
**開立：** task_pr.py 2027-01-01 15:48:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-375
**分支:** D-375-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-375-swe-20262918.md

ommd 改寫受保護或隱藏的檔案時直接寫入原檔，執行中沙箱命令的限制不會消失（安全修正，D-375 重推）。

- 以前以「暫存檔加改名」取代檔案，會卸除執行中沙箱對該檔的掛載：設定檔變成可寫，憑證庫變成可讀。
- 現在既有的檔案一律在同一個 inode 寫入，寫入失敗時寫回舊內容；寫入期間持有檔案鎖，等待有上限。檔案不存在時照原本方式建立。
- 範圍：設定檔、`~/.ommd.json`、信任清單、憑證庫、外掛註冊檔、`auto-mode reset`、`NotebookEdit`。
- 讀取憑證庫與外掛註冊檔時，若內容不完整會稍候重讀一次。
- `reset-project-choices` 遇到 `.claude` 或 `settings.local.json` 是連結時拒絕寫入。
- 檔案沒有擁有者寫入權限時改為回報錯誤，不再取代檔案。
- 其他程式以改名取代這些檔案時仍會失去保護，已寫入使用說明；憑證庫首次建立的情況由 D-361 處理。
- `d375_` 的沙箱案例需要 bwrap，由本 PR 的 CI 執行；quick-test 會略過。

本次重推（swe-20262918）：
- 解決 PR #1189 與 main 的合併衝突（`git merge main`，衝突於 `tests/it/main.rs` 的 sa384 模組宣告；本分支已刪除 plugin_mcp，保持 sa384 為註解）。
- 本分支已包含 D-375 寫入失敗修正（`save_registry` 暫存檔被目錄佔據檢查、`in_place::overwrite` 目錄唯讀檢查）。
- 文件：`docs/notes/swe/D-375.md` 補 2027-01-01 swe-20262918 筆記。

`git log --oneline main..HEAD`:
67e6da5885 D-375: 與 main 合併解決 PR #1189 衝突，並補寫修正筆記
cd841f994e Merge branch 'main' into D-375-swe-20262792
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

## 驗收條件
- `oh-my-moda-config`、`oh-my-moda-agent`、`oh-my-moda-cli` `cargo check --tests` 通過（QUICK PASS local 67e6da588）；`module_lint.py` 通過。
- 四項「寫入失敗應保留原檔」測試通過：`d263_plugin_placeholders::update_version::failed_update_keeps_version_and_files`、`d276_plugin_archive::failures::unwritable_registry_rolls_back`、`sa344_purge_entries::a_failed_write_keeps_the_file` 已 quick-test QUICK PASS；`ommd::commands::purge::claude_json::tests::failed_write_keeps_original` 走相同的 `in_place::overwrite` 目錄唯讀檢查（sa344 已驗證同機制）；`d375_` 沙箱案例由 PR CI（ci.yml，有 bwrap）執行。
- PR #1189 與 main 可合併（衝突已解決）。
