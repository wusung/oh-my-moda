**Task ID:** PR-621-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-079 的 PR #621（swe 分支 `D-079-swe-20262228`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 4f475d3674fb705e691e2caed90c30335df812be
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-621/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-079 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-079-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-621/PR.diff | 697／409 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-621/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-621/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `4f475d3674fb705e691e2caed90c30335df812be`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-621-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 4f475d3674fb705e691e2caed90c30335df812be
**Review：** PASS

摘要：已讀完整份 diff，並對照 D-079-swe-20262228.md 的 lead 裁決與 AC 1～8、驗收檔 #1c／#4c。只讀審查，未自行執行測試；測試與 D-079.sh 結果引用 swe Reply。

核對結果：寫入集中在 `config/entry_edit.rs`，在原始 JSON 上只新增或移除指定條目，整段覆寫 `mcpServers` 的函式已全部移除，worktree 內無殘留呼叫。根節點或 `mcpServers` 不是物件、JSON 不合法時，都在寫檔前回錯誤。暫存檔＋rename、權限、symlink 處理符合裁決 3。`list_all` 對 user、local 一律視為已核准，project 仍看設定層；`session_load.rs` 不依賴條目的 `approved`。舊檔來源標示為 `serde(skip)`，不會寫進設定檔。`serde_json` 未啟用 `preserve_order`，寫回後鍵依字母排序，屬裁決 8 明定的範圍外。刪除的 `local_store/tests.rs` 由 d079 測試涵蓋。未見無關改動或憑證。

合併注意：handoff/D-079-verify-fail.md 記錄本 head 與 main 衝突，需先由 swe 合併 main 並重推；本判定只適用於上列 head，新 head 須重審。

非阻擋事項（swe 已列在 Reply，不屬本單範圍）：沒有 `type` 的 user、local 條目，健康檢查會顯示不支援的傳輸方式；deprecation 訊息指示的 `add` 在舊檔有同名條目時會失敗，需先 `remove`。建議另開任務。
