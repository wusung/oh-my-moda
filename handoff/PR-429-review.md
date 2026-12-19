**Task ID:** PR-429-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-090 的 PR #429（swe 分支 `SA-090-swe-20261890`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** afe3cbd0053d044a06884e2ecde2799ec8d93dcd
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-429/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-090 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-090-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-429/PR.diff | 435／143 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-429/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-429/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `afe3cbd0053d044a06884e2ecde2799ec8d93dcd`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-429-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** afe3cbd0053d044a06884e2ecde2799ec8d93dcd
**Review：** PASS

SA-090 對照 REQ-079 修訂版（e553e1fe9）逐條核對都符合。FR-079-01：已刪除 generate_token()／subscription_active()，憑證只從 stdin 或終端機不回顯輸入（termios 關 ECHO，讀完後還原）讀取，clap 會拒絕多出來的 argv（整合測試有涵蓋）。FR-079-03／AC-079-01：用 AnthropicModel::list_models 打 GET /v1/models 驗證，任何非 2xx 都報「憑證無效…未寫入任何檔案」並 exit 1，驗證通過前不建目錄也不寫檔（測試斷言 .ommd 不存在）。AC-079-02：OpenOptions mode(0o600) 建檔時就是 0600、目錄 0700，確認訊息不含憑證，錯誤訊息經 redact 遮蔽。AC-079-03：沿用既有 build_model 後援；integration test 斷言送出的 x-api-key 都是該憑證。AC-079-04：default.rs 只改一行，改呼叫 describe_model_error，判斷條件「model_api_key 為空且有 setup token」與後援條件一致，401 時才換成失效訊息。FR-079-05：auth logout 刪檔，有整合測試。remove_setup_token_file 刪掉的 NotFound 分支與 Err(_) 結果相同，行為沒變。libc／tempfile 已在 cli 的 Cargo.toml；list_models、http_status_of、HttpStatusError、model_api_key 都存在於現行程式碼。自動檢查列的疑似憑證 sa090_setup_token.rs:14 是測試假值 "sk-moda-test-credential-not-a-secret"，屬誤報；docs/notes/swe/SA-090.md 與 tests/acceptance/SA-090.sh 都是本任務檔案。以下為非阻擋備註：(a) NFR-079-03 的 TLS 依端點設定，程式沒有強制 https（假端點測試需要 http）；(b) 網路逾時或 5xx 也會報「憑證無效」，訊息偏籠統，但不寫檔，符合 fail-closed；(c) 在不回顯輸入時按 Ctrl-C，終端機回顯不會還原。
