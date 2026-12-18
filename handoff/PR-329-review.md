**Task ID:** PR-329-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-107 的 PR #329（swe 分支 `SA-107-swe-20261719`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 033d47d8b740d52baea314c6aa66a32134dc04c2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-329/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-107 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-107-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-329/PR.diff | 301／31 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-329/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-329/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `033d47d8b740d52baea314c6aa66a32134dc04c2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-329-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 033d47d8b740d52baea314c6aa66a32134dc04c2
**Review：** PASS

本 PR 實作 SA-107 /autocompact 自動壓縮視窗：新增 crates/oh-my-moda-agent/src/autocompact.rs（解析 settings.context.autocompact 的 tokens:<N>、純數字、auto、disabled；超過閾值時將較舊對話壓縮為單一摘要條目並保留最近區段）、autocompact/tests.rs 14 單元測試；在 lib.rs 登記模組、loop_.rs（run/run_streaming 組訊息前呼叫 apply_autocompact）、cli 的 args.rs 與 setup.rs 新增 --autocompact 並覆寫 settings.context.autocompact，全部 17 處 load_settings 呼叫點皆已更新，無遺漏。符合 REQ-107 / REQ-009 的臨界值壓縮與「未指定則維持原有行為」。未發現正確性缺陷（無使用者輸入 unwrap/panic、無錯誤被吞掉）、未刪除既有行為、亦無與任務無關改動（args.rs 僅文件字句與尾部空白行微調）；無 scripts/hooks/AGENTS.md 碰觸、無憑證、無備份暫存檔、無巢狀重複目錄，與 files.txt 及自動檢查一致。保留項（非阻礙）：`auto` 僅解析不執行（模組註解已標註 reserved / currently no-op），視窗大小自動決策（REQ-009 FR-009-02 / AC-009-01）為需求文件標註的未決項（M2），建議後續迭代處理，不列為本 PR 缺陷。建議合入 main。
