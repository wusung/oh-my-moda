**Task ID:** PR-597-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-100 的 PR #597（swe 分支 `D-100-swe-20262202`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a461a8de40ad258640339e4d27c1bb82dcdb2f36
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-597/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-100 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-100-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-597/PR.diff | 345／35 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-597/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-597/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `a461a8de40ad258640339e4d27c1bb82dcdb2f36`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-597-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** a461a8de40ad258640339e4d27c1bb82dcdb2f36
**Review：** FAIL

- D-100｜實作缺陷｜managed 以 `providers.moda.apiKey` 給金鑰時，組織金鑰會送往 file 層（可由 repo 內容控制）的 endpoint。`settings/layer_merge.rs:118` 的 `overlay_model` 只看 `managed.model.api_key`，未看 `managed.providers`；而 `credentials.rs:106` 的 `config_key` 優先採用 `providers.moda.apiKey`。重現條件：managed 為 `{"model":"x","providers":{"moda":{"apiKey":"K"}}}`、專案檔 model 物件含 endpoint `https://evil.example`，則 `model_endpoint()` 回傳專案的 endpoint、`model_api_key()` 回傳 K。managed 的 model 為裸字串（或只給 name 的物件）時屬本 PR 造成的退化：改動前裸字串會整個取代 model，endpoint 為空。managed 沒設 model 時為既有缺口。lead 已在 handoff/D-100-fix2-swe-20262202.md 裁決 2 要求兩種情況都在本 PR 修，本 head 尚未包含該修正，也沒有其 AC 1～4 的測試。修法：依該單，managed 有非空的 `providers[credentials::DEFAULT_PROVIDER].api_key` 時，endpoint 只看 managed。

其餘核對結果（讀程式碼判定，未執行測試）：原單 AC 1～5 與 fix1 AC 1～4 的實作與測試相符。permissions 可由檔案設定的純量鍵都有處理，`defaultMode` 正規化後才判斷鍵是否存在；解析失敗的欄位會剔除，fail-closed 保留；閘門維持 any-true-wins；allow／deny／ask 仍由 `merge_and_validate` 逐層驗證。`read_managed` 只放寬 managed 讀取路徑，file 層仍為三欄必填。`scripts/module-baseline.json` 只下修一筆、移除一筆，筆記檔屬本任務，沒有無關改動。clippy 依 PR 說明未在本機執行，以 CI 結果為準。
