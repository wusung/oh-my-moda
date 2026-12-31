**Task ID:** PR-1097-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-366 的 PR #1097（swe 分支 `SA-366-swe-20262771`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** eb977c495f6322749fa48817836375c28f9a3788
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-366 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-366-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-02.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-03.diff | 4329／66 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `eb977c495f6322749fa48817836375c28f9a3788`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1097-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** eb977c495f6322749fa48817836375c28f9a3788
**Review：** PASS

本次範圍（REQ-324 第 1、2 張：登入、帳號保存、更新、登出、CLI 與會話入口、沙盒隱藏）與對應條文相符，未發現可重現的缺陷。PR 說明的暫緩原因已處理：`.ommd/chatgpt` 整個目錄列入沙盒隱藏清單，啟動沙盒前先建立目錄，並有「執行中才寫入 token 仍讀不到」的測試。模型清單、請求差異、錯誤處理與顯示屬第 3 張，未列入本次判定。本審查只做靜態閱讀，未執行測試，審查資料內也沒有 CI 結果。

碰資源類路徑 `tests/fixtures/sa366/id_tokens.json`，依流程由使用者在 GitHub 合併。疑似憑證兩處測試檔是假金鑰；`docs/usage.md:4860` 不在本次 diff 內。

**備註：**
- Windows 沒有跨程序鎖（`accounts.rs` 的 `Store::update` 非 Unix 分支、`refresh.rs` 的非 Unix `try_lock` 直接回成功），FR-324-15「以檔案鎖確保只有一個更新」在 Windows 未達成。`refresh::usable` 目前沒有產品呼叫端，現在無法由使用者操作重現；第 3 張接上模型請求前應補。
- `commands/auth/chatgpt/paste.rs` 的讀取執行緒在收到一行或輸入關閉後結束並還原終端，之後換取 token 或續等瀏覽器期間的 Ctrl+C 不再由它處理。會話內此時按 Ctrl+C 的行為沒有測試（FR-324-05），未實測。
- 帳號選單寫「直接按 Enter 使用目前的帳號」，實際上使用中帳號已登入時會重新開瀏覽器授權（`chatgpt.rs` 的 `picked`）；文件寫的是重新登入，提示文字可改一致。
- 首次登入時 `--email` 沒有帶入授權網址的 `login_hint`（只用於挑選既有帳號）。
- `docs/notes/swe/SA-366.md` 前段「尚未做 2b」已過時；`docs/usage.md` 尚未寫 preview 狀態與 Plus 五小時上限共用（FR-324-25），第 3 張補齊。
- AC-16（真實帳號）未驗證，依 OQ-3 不擋合入。
