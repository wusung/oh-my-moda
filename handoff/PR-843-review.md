**Task ID:** PR-843-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-383 的 PR #843（swe 分支 `SA-383-swe-20262454`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7668a8c3fae962af3607b71685bcae8cb37ee24d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-843/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-383 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-383-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-843/PR.diff | 323／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-843/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-843/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `7668a8c3fae962af3607b71685bcae8cb37ee24d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-843-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 7668a8c3fae962af3607b71685bcae8cb37ee24d
**Review：** FAIL

- SA-383｜實作缺陷｜未達 FR-333-01（輸出風格須在載入與安裝時警告並列數量）與 FR-333-02：manifest 以 `outputStyles` 宣告的輸出風格完全未讀取。`oh-my-moda/crates/oh-my-moda-agent/src/plugin/unsupported.rs:21` 只執行 `count_md(root/output-styles)`，而 `plugin/manifest.rs:52` 已將 `outputStyles`（路徑或路徑陣列）列為合法欄位。輸入 A：技能＋`plugin.json` 的 `"outputStyles":"./styles/"`＋`styles/terse.md`，執行 `plugin install` 或 `--plugin-dir` → 沒有任何元件警告，風格也未載入。輸入 B：同上但沒有技能 → `present()`（unsupported.rs:29-30）為 false，回報 `no plugins found`，exit 1。

上一輪的兩項（預設目錄 `output-styles/` 列入警告、`commands` 物件格式計鍵數）已修正。建議修法：`counts()` 的輸出風格比照 `listed()` 讀 manifest 的 `outputStyles`，有宣告時以宣告為準（宣告為目錄時遞迴計其下 `.md`，路徑不得離開外掛）；補「僅以 manifest 宣告輸出風格」的單元測試。

**備註：**
- `plugin/unsupported.rs:58-65`：`agents`／`commands` 宣告為目錄字串或陣列內含目錄時，每項只計 1，數量偏低。
- `plugin/unsupported.rs:75-99`：`mcpServers` 指向 `.mcpb`／`.dxt` 時解析不出 JSON，不計入也不警告（FR-333-03 指定依 FR-333-01 警告）；可於本次一併處理或併入 SA-384。
- `themes`、`workflows`、`experimental` 內宣告的元件未納入 `counts()`／`present()`；FR-333-01 未逐一點名，建議 SA 確認是否屬「CC 支援的元件」。
- 整合測試未涵蓋 AC-333-02 的 `--plugin-dir` 路徑；程式路徑（`loading.rs:35`）靜態檢視可通過。
