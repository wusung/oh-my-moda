**Task ID:** PR-1026-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-276 的 PR #1026（swe 分支 `D-276-swe-20262670`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f43a70a12169e59117f512599a768f20ed193b19
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1026/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-276 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-276-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1026/PR.diff | 938／84 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1026/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1026/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `f43a70a12169e59117f512599a768f20ed193b19`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1026-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f43a70a12169e59117f512599a768f20ed193b19
**Review：** FAIL
- D-276｜實作缺陷｜安裝紀錄寫入失敗後，雖可還原舊版並以結束碼 1 結束，但 `.staging-` 暫存目錄（含被拒的新版）殘留於 `~/.ommd/plugins/`，違反驗收條件「失敗時不留暫存目錄與下載檔」。可複現：建立 `~/.ommd/plugins/registry.json.tmp` 為目錄（封鎖原子寫入），再以同一來源重裝 `.zip` → 換版已完成、寫入失敗、舊版已還原，但 `plugins/.staging-<隨機>/rejected` 與空的 `new/` 不被刪除。原因：`install.rs:176-180` `persist_plugin_entry` 在 `placed.map(Placed::roll_back)` 之後呼叫 `std::process::exit(1)`；`process::exit` 不執行 Drop，`Placed.staging: TempDir` 不會被清除。git 路徑同樣透過 `git_install.rs:130-136` 將 `placed` 傳入同一函數，故同樣受影響。

**備註：**
- 其餘驗收條件已核對符合合併單：兩來源皆先解壓到 `archive/<來源雜湊>/<名稱>` 再登記；同一來源重裝取代、不同來源同名不互相覆蓋；下載／驗證／換版失敗結束碼 1 與紀錄不變；zip 內 `..`、絕對路徑與符號連結不會寫出 `archive/` 外（`safe_enclosed_name`、`ensure_inside`、`extract_zip_into` 以一般檔案寫入連結目標內容）；網址登錄名與訊息去掉帳密與查詢字串（查詢字串時加 `#<雜湊>`）；安裝紀錄損壞時 `.zip` 安裝停止並不覆寫；install 命令失敗以 `warn_failed_commands` 與 `plugin update` 相同寫法列至 stderr，結束碼與 `--json` 欄位不變。
- diff 內無 scripts／hooks／.claude／.github／AGENTS.md 變更、無備份暫存檔、無巢狀重複目錄、無衝突標記、無可疑憑證；`crates/` 外無會編譯的 `.rs`。
- 本審查為靜態程式碼審查，未自行執行 CI；上述缺陷為可靜態複現的程式碼缺陷與驗收條件違背，判定不依賴 CI 結果。
