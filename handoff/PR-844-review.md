**Task ID:** PR-844-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-220 的 PR #844（swe 分支 `D-220-swe-20262457`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** fc3cf35b9efab9bf4a54ecfdcab5bd93077cb567
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-220 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-220-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/PR.part-02.diff | 2269／123 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `fc3cf35b9efab9bf4a54ecfdcab5bd93077cb567`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-844-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** fc3cf35b9efab9bf4a54ecfdcab5bd93077cb567
**Review：** FAIL

- D-220｜實作缺陷｜`find … -exec` 的 `{}` 代換少算長度，可耗盡記憶體。`oh-my-moda/crates/oh-my-moda-config/src/permission/protected/found.rs:51` 的 `marks` 只數「含 `{}` 的字詞數」，`:67` 以 `len + marks * with.len()` 扣預算；`replaced`（`:14`）卻換掉字詞內每一處 `{}`。輸入：起點為約 15,000 字元的路徑 `/aaa…`，命令 `find /aaa… -exec echo {}{}…{} \;`（單一字詞含 8,000 個 `{}`，整串約 3.1 萬字元）。預算 50,000 放行前兩種內容（約 16,007＋31,007），實際配置 8,000 × 15,001 ≈ 1.2 億個 `Ch`（數 GB），在權限判定階段就讓 ommd 記憶體耗盡或被系統終止；此判定沒有命令長度上限，各權限模式都會執行。修法：依 `{}` 的出現次數扣預算（或代換前先算出實際總長度），並加一個單一字詞含多個 `{}` 的回歸測試。（由程式碼推算，review 只讀，未實際執行。）

其餘抽查的 AC-153-20～27 對應實作與測試，未發現其他需退回的項目。

**備註：**
- `permission_rules/bash/variants.rs` 的 `odd` 只認「以 `{` 開頭」的大括號：沒有變數指定時，`t{ouc,}h f` 這類字中大括號不會展開比對，有 `x=1;` 時才會；FR-153-37、38 未要求，且與模組註解「含大括號時也列出」的範圍不完全一致。
- `docs/notes/swe/D-220.md` 與 PR 說明未記載 AC-153-27 要求的 release 判定時間（參考值 5 ms）。
