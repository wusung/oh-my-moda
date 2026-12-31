**Task ID:** PR-1097-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-366 的 PR #1097（swe 分支 `SA-366-swe-20262771`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8678ee51577314ef54735a16b4c28aca03a432e3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-366 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-366-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-02.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-03.diff | 4300／66 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `8678ee51577314ef54735a16b4c28aca03a432e3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1097-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8678ee51577314ef54735a16b4c28aca03a432e3
**Review：** FAIL
- SA-366｜實作缺陷｜FR-324-12「登入成功後顯示一次」在 NoPlan 後重新登入的路徑完全不顯示。重現：帳號檔為空 → `ommd auth login --provider chatgpt`（或 `/login chatgpt`）且未同意訂閱額度 → `oh-my-moda/crates/oh-my-moda-agent/src/auth/chatgpt/sign_in.rs:60` 以 `remember` 寫入一筆沒有 token 的身分 → 依錯誤訊息重新登入並同意 → 登入成功，但 `oh-my-moda/crates/oh-my-moda-cli/src/commands/auth/chatgpt.rs:69` 的 `saved.accounts().is_empty()` 為 false，「對話內容會送到 OpenAI、用量管理網址」的說明一次都沒出現，之後登入也不會再出現。實作符合 `handoff/SA-366-swe-20262765.md` 裁決 11 的字面條件，但該條件沒有涵蓋 NoPlan。修法：改以「是否曾成功登入並顯示過說明」判斷（例如在帳號檔保存旗標；只看目前有無 token 會在登出後重複顯示），並加測試：先放一筆只被 remember 的身分，成功登入後有說明；已顯示過的帳號登出再登入則沒有。

只找到上述一項阻擋缺陷。沙盒隱藏清單已含 `.ommd/chatgpt` 整個目錄，掛載前會先建立目錄，PR 說明中「暫緩合併」所列的原因在此 head 已處理。自動檢查列出的測試假金鑰與 ID token fixture 是假資料。本次只讀 diff 與原始碼，沒有執行測試。

**備註：**
- REQ-324 FR-324-13 仍寫 `~/.ommd/.chatgpt.json`，實作為 `~/.ommd/chatgpt/accounts.json`；依 lead 2026-12-31 裁決（`handoff/SA-366-token-hide-swe-20262775.md`）變更，需請 SA 更新 REQ。
- 相同電子郵件的多筆帳號在選單與 `auth status --text` 顯示的文字相同，使用者只能靠順序分辨（`commands/auth/chatgpt.rs` 的 `label`）。
- `sign_out_all` 有任一帳號回錯誤時，`logout_all` 直接回錯誤，其他帳號的「遠端撤銷未確認」提示不會印出。
- 推測、未實測：會話內在「回呼網址：」按 Ctrl+D 後，貼上執行緒結束，剩餘等待期間的 Ctrl+C 可能無法取消登入。
