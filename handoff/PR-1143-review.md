**Task ID:** PR-1143-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-369-prA 的 PR #1143（swe 分支 `SA-369-prA-swe-20262775`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 99a3148920ab01f3b276cf74d3342c87d0401efa
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1143/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-369-prA | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-369-prA-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1143/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1143/PR.part-01.diff | 1309／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1143/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1143/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `99a3148920ab01f3b276cf74d3342c87d0401efa`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1143-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 99a3148920ab01f3b276cf74d3342c87d0401efa
**Review：** PASS

PR-A 範圍（FR-325-01～07：產生腳本、核准清單、快照、內嵌載入、授權、`doctor`）符合條文與設計第 3 節，未發現可重現缺陷。`Commands::Doctor` 的三處比對皆已同步；`doctor_report` 僅由 `doctor` 與其測試呼叫，一般啟動路徑不解析型錄（NFR-325-01）；`test-provider-catalog` 僅由 cli 的 dev-dependency 啟用；`scripts/` 的兩個新檔屬本任務範圍。本判定為靜態審查，審查資料內沒有 CI 結果，build／test／lint 由腳本另行判定。

**備註：**
- NFR-325-02（執行檔增加 ≤ 500 KB）與 NFR-325-03（首次載入 ≤ 100 ms）尚未量測；lead 派工單指定留給 GitHub 建置，AC-19 結案前須補數字。
- checks.md 列的疑似憑證 `docs/usage.md:4835` 不在本 PR diff 內（本 PR 對該檔只在 2405 行附近新增 2 行）。
- `scripts/tests/test_provider_catalog.py` 的 `read_text()`／`write_text()` 未指定 `encoding="utf-8"`；CI 的 unittest 跑在 ubuntu，不受影響，非 UTF-8 locale 的 Windows 本機執行可能失敗。
- 本單表格的合併單路徑 `handoff/SA-369-prA-merge-platform.md` 不存在，實際讀的是 `handoff/SA-369-merge-platform.md`。
