**Task ID:** PR-1178-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-441 的 PR #1178（swe 分支 `SA-441-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 5f15a8eb71fb375dec0420824733df5224fa203a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1178/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-441 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-441-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1178/PR.diff | 55／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1178/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1178/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `5f15a8eb71fb375dec0420824733df5224fa203a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1178-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 5f15a8eb71fb375dec0420824733df5224fa203a
**Review：** PASS

SA-441：`Bash` 權限詢問游標在第 1 項（`Yes`）時 `Shift+Tab` 與 `Tab` 等效，開始輸入附加說明；`back_tab`（接受編輯／不再詢問）保留優先，維持現行行為；游標在其他項目，或非 `Bash` 詢問，按 `Shift+Tab` 不作用。實作符合任務說明與 REQ-407 FR-407-16 在本任務範圍內的行為（dialog.rs:35 `amend_on_back_tab` 僅於 `bash` 設 `Some(0)`；menu.rs:174-184 `back_tab` 先分支，`amend_on_back_tab` 僅於 `back_tab` 為 `None` 且游標吻合時才開編輯）。新增 4 筆單元測試分別驗證僅 Bash 設 amend、其所在項開始輸入、其他項／無指定項不作用、back_tab 優先於附加說明。CI 已於同一 head 顯示 oh-my-moda-ui 119 項、oh-my-moda-agent 1733 項通過，不以測試為 FAIL 理由。自動檢查項目（無巢狀重複目錄、無備份暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 變更、無資源策略路徑）皆符。

**備註：**
- REQ-407 FR-407-16 與 D-443 實測表：`Bash` 游標在 `No` 時 CC 行為為開啟附加說明（拒絕）；本實作於 `No` 與其他選項不作用，SA-441 交辦文件與 docs/notes/swe/SA-441.md 均將其列為「未實測、待 sa」。PM D-443 裁決要求 `No` 上「不核准、不切模式」，本實作符合（更嚴格），不列為 FAIL，建議 sa 補判後再放寬。
- docs/usage.md:4839 私密金鑰旗為既存文件範例（placeholder），不在本次 diff 變更行（6662-6663）內，不屬本 PR 範圍，不予處理。
- `Bash` 詢問同時有 accept edits 項或 save rule 時，`back_tab` 仍先被選定（dialog.rs 現行行為未變），SA-441 同樣標註待 sa，不列為 FAIL。
