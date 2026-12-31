**Task ID:** D-276
**來源：** 任務分支 `D-276-swe-20262670` 的 PR #1026 review agent FAIL（head f43a70a12169e59117f512599a768f20ed193b19），PR https://github.com/wusung/oh-my-moda/pull/1026
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-276｜實作缺陷｜安裝紀錄寫入失敗後，雖可還原舊版並以結束碼 1 結束，但 `.staging-` 暫存目錄（含被拒的新版）殘留於 `~/.ommd/plugins/`，違反驗收條件「失敗時不留暫存目錄與下載檔」。可複現:建立 `~/.ommd/plugins/registry.json.tmp` 為目錄（封鎖原子寫入），再以同一來源重裝 `.zip` → 換版已完成、寫入失敗、舊版已還原，但 `plugins/.staging-<隨機>/rejected` 與空的 `new/` 不被刪除。原因:`install.rs:176-180` `persist_plugin_entry` 在 `placed.map(Placed::roll_back)` 之後呼叫 `std::process::exit(1)`；`process::exit` 不執行 Drop，`Placed.staging: TempDir` 不會被清除。git 路徑同樣透過 `git_install.rs:130-136` 將 `placed` 傳入同一函數，故同樣受影響。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-276` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 裁決：審查誤判，由 swe-ommd 處理（2026-12-30）

- **誤判依據：** `Placed::roll_back(self)` 取得所有權，返回時就丟棄 `staging` 並刪除暫存目錄，早於 `persist_plugin_entry` 的 `process::exit(1)`。
- **測試證據：** `d276_plugin_archive::failures::unwritable_registry_rolls_back` 的步驟與審查所寫的重現方式相同（把 `registry.json.tmp` 建成目錄再重裝），並以 `assert_clean` 確認沒有 `.staging` 目錄。該測試在同一 head `f43a70a12` 通過：run 52650371998（cli 整合 2848 項）與本 PR 的 `build-test`。
- **處理：** 不改行為，只在 `roll_back` 補註解說明清除時機，推送新 head 後重新審查。
- **由 swe-ommd 在原分支執行。其他 swe 若收到本單，不要改任何檔案，直接停下並通知 lead。**
