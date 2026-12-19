**Task ID:** PR-405-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-209-swe-ommd-edit-failure-defect 的 PR #405（swe 分支 `SA-209-swe-ommd-edit-failure-defect-swe-20261858`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0f5f7b6773c14ae22d8c76c0ac341a3ef66faf92
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-405/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-209-swe-ommd-edit-failure-defect | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-209-swe-ommd-edit-failure-defect-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-405/PR.diff | 74／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-405/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-405/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `0f5f7b6773c14ae22d8c76c0ac341a3ef66faf92`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-405-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 0f5f7b6773c14ae22d8c76c0ac341a3ef66faf92
**Review：** PASS

SA-209-swe-ommd-edit-failure-defect：diff 僅改 crates/oh-my-moda-agent/src/tool/edit.rs 與其單元測試，與合併單「改了哪些檔與原因」一致；未動 scripts/hooks/AGENTS.md，無巢狀重複目錄、備份暫存檔、衝突標記或憑證。修改於讀取時去除 UTF-8/UTF-16 BOM 並將 \r\n/\r 正規化為 \n 後再比對 old_string，寫回時依 has_crlf 保留原始換行風格，直接對應合併單「根因」與「修改」；新增 edits_utf8_with_bom、edits_crlf_preserves_line_ending 兩測試，使 edit 工具單元測試共 7/7，符合驗收條件。錯誤仍以 ? 傳播未被吞掉，0 匹配仍回報「String not found」，>1 仍拒絕猜測，無行為刪除或與任務無關的改動。cargo check/cargo test 以 CI 最終判定為準；靜態審查未發現正確性缺陷，判定 PASS。
