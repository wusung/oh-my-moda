**Task ID:** PR-497-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-064 的 PR #497（swe 分支 `D-064-swe-20261966`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 42e45e0cca89d4de0733850efa9212e790d1c59a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-497/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-064 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-064-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-497/PR.diff | 537／46 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-497/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-497/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `42e45e0cca89d4de0733850efa9212e790d1c59a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-497-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 42e45e0cca89d4de0733850efa9212e790d1c59a
**Review：** PASS

D-064 審查摘要：diff 全部 1423 行讀完。合併單沒有 REQ 編號，以合併單的「裁決對照」為驗收依據，逐項相符。(1) `-p` 未設模型時，`require_print_model` 呼叫 `/v1/models`，在 stderr 列出模型 id 與設定提示，並註明清單來自 `/v1/models`、不保證可用，再以 exit 1 結束，不送 messages 請求；`/v1/models` 失敗時說明原因，同樣非零結束。(2) 互動模式的歡迎畫面顯示 `Model: (not set)`。`block_unset_turn` 先在 await 前釋放 Mutex，再略過本回合，session 繼續，`/model` 設定後可正常對話（d064_f 測試覆蓋）。(3) 新增 `resolve_model()` 作為唯一來源，刪除寫死的 `"moda"`。`ModaModel.model` 改為 `Option`，未設定時在送請求前回錯。工作目錄實查（worktree，非 diff）：CLI 的 12 個 `ModaModel::new` 呼叫點都已改用 `with_default_model`，其餘呼叫點只在 agent 測試與 skills 範例。(4) 別名展開與 model_policy 不變。enforce 改道時，警告訊息的 from 顯示 `(未設定)`。(5) `auth::active_provider` 在未設模型時退回憑證庫鍵 `moda`，屬於避免 auth status 回歸的必要修正。改了 3 處既有斷言，都只把預期值從舊的 `"moda"` 預設改成未設定，有說明。其餘 34 個整合測試檔只補 `OMMD_MODEL=moda`，斷言未改。`scripts/module-baseline.json` 只把 settings.rs 行數基準同步為 1496：settings.rs 淨減 1 行，與 main 的 1497 對得上。這屬於 module_lint 的必要配套，不是改腳本邏輯。疑似憑證 `sa090_setup_token.rs:15` 不在本 PR 的改動行內（本 PR 只改該檔第 86 行），屬既有的測試假值。沒有備份檔、巢狀目錄或 crates/ 外的 .rs。非阻擋觀察：`auto_mode/critique.rs:41` 等少數路徑在未設模型時仍以空字串模型送出請求。這不是回歸，舊值 `"moda"` 同樣會得到 HTTP 400，也不在裁決範圍內；需要一致的提示可另開單。
