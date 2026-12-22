**Task ID:** PR-597-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-100 的 PR #597（swe 分支 `D-100-swe-20262202`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1f42529966785ddc4fe7e07d389216c129d41bdd
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-597/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-100 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-100-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-597/PR.diff | 389／35 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-597/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-597/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `1f42529966785ddc4fe7e07d389216c129d41bdd`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-597-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 1f42529966785ddc4fe7e07d389216c129d41bdd
**Review：** PASS

摘要：讀完全部 diff，並對照 worktree 原始碼（settings.rs、layer_merge.rs、credentials.rs）與 lead 三張派工單（原單、fix1、swe-20262206）。只做靜態審查，未執行測試；測試數字為 swe 自報，以 CI 為準。

驗收條件：原單 AC 1～5、fix1 AC 1～4、補修 AC 1～5 都有對應實作與測試。`LayerKeys::collect` 在所有區段解析後執行，先剔除解析失敗的欄位，壞值不會被當成「有設定」。`PermissionsSettings` 可由檔案設定的純量鍵全部涵蓋，含 `plans_directory` 別名與 `defaultMode` 正規化。

安全行為：managed 有金鑰時（以實際解析金鑰的 `config_key` 判斷），endpoint 只取 managed；省略欄位只放寬 managed 讀取路徑，file 層仍三欄必填。閘門維持 any-true-wins，managed 解析失敗仍 fail-closed，權限規則仍由 `merge_and_validate` 驗證後重填。

範圍：`scripts/module-baseline.json` 只下修一筆、移除一筆，沒有放寬上限；`settings.rs` 新增 `layer_keys` 已由 lead 接受。無無關改動、暫存檔或真實憑證（測試皆為假 key）。

不阻擋合入的既有問題（建議另案）：managed 只給 `model.api_key`、file 層有 `providers.moda.apiKey` 時，`config_key` 以 `providers` 優先，實際使用的是 file 層金鑰，managed 金鑰不生效。本 PR 之前即如此，且不會外送 managed 金鑰；派工單的 AC 未涵蓋此組合。
