**Task ID:** PR-816-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-102 的 PR #816（swe 分支 `D-102-swe-20262433`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** fc6f61aa0ab9cab695af26ea1062cb436909a4a0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-816/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-102 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-102-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-816/PR.diff | 68／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-816/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-816/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `fc6f61aa0ab9cab695af26ea1062cb436909a4a0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-816-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** fc6f61aa0ab9cab695af26ea1062cb436909a4a0
**Review：** FAIL
- D-102｜實作缺陷｜驗收條件未達成：`D-102-redo-lead.md`「測試」要求「頂層 `/<名稱>` 對三種來源皆觸發技能內文（stub 收到技能內文）」並由 qa 重跑 #1～#3。重現：互動模式 `ommd --plugin-dir <qadir>` 送 `/qadir` → `interactive.rs:386-391` 只 `println!` handler 回傳字串後 `return`，不呼叫模型；回傳值是 `skills.rs:270-276` 的技能內文（經 `slash_commands.rs:214-221`）→ 畫面印出內文，模型請求 0 次，`tests/acceptance/D-102.sh` 的 `hit=False`，#1～#3 仍 FAIL（`--plugin-url`、registry 同路徑）。

三個新測試只斷言 `handle_command` 回傳字串含內文，未驗證模型請求，因此抓不到此缺口。修正方向：互動模式的頂層 `/<名稱>` 命中 prompt 型技能時，把展開後的內文送進模型回合；補以 stub 模型記錄請求內容的測試。判定依據為讀碼，本輪未執行程式。

**備註：**
- lead 單同時要求「與 `/skill <名稱>` 共用查找路徑」與「`/skill <名稱>` 行為不變」；`/skill` 目前只印內文，故送模型只應加在頂層 `/<名稱>`，共用範圍限查找。
- 頂層分派未檢查 `user-invocable: false` 與 `skillOverrides: off`（`slash_commands.rs:216`）；`/skill <名稱>` 為既存同樣行為。改為送模型時建議一併處理（REQ-296 FR-296-04 對 `-p` 已規定不送模型）。
- 設定搜尋路徑中的非外掛技能也成為頂層可執行（含有 script 的技能），swe 已在 `D-102-swe-20262433.md` 說明。
- 判定表內但 `handle_slash_command` 無分支的名稱（例：`/cost`、`/model`）也落入 `_ =>`，若未被 CLI 先攔截，同名技能會被執行。
- `SKILL.md` 載入失敗的技能在頂層回 `Unknown command`，`/skill <名稱>` 則顯示載入錯誤原因。
- swe 回報 `cargo test --workspace` 兩次均有 2 個 PTY 測試逾時失敗、單獨執行通過；本輪未查證。
