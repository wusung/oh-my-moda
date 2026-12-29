**Task ID:** PR-956-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-119 的 PR #956（swe 分支 `D-119-swe-20262578`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 41de5ea38778f013801455fb9bf745eaea009622
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-956/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-119 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-119-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-956/PR.diff | 889／55 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-956/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-956/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `41de5ea38778f013801455fb9bf745eaea009622`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-956-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 41de5ea38778f013801455fb9bf745eaea009622
**Review：** PASS
審查摘要：D-119（PR #956，18 檔，+889/−55）全部讀完。自動檢查：無巢狀重複目錄、無備份／暫存檔、無衝突標記、未碰 scripts／hooks／.claude／.github／AGENTS.md；兩處「openai-key」規測皆為測試用假值（sk-TESTONLY…／fake），非真實憑證。簽名變更的 `classify`、`classifier_gate`、`classifier_gate_inner`、`build_classifier_prompt` 在 diff 內全部同步更新（skill_call.rs 及各單元測試）；`tool_permission.rs` 的 `self.classify` 為 `AgenticLoop` 自有方法（回傳 ToolClass），不受影響；worktree_access 的 `.classify()` 為詞元分類，亦無關。`CATEGORIES` 為 environment/allow/soft_deny/hard_deny，符合 AC-067-14；d044 規則測試改為斷言使用者層與 --settings 規則四個標記全數進入分類器，專案規則維持不外洩，符合 REQ-067 FR-067-07。分類器失敗維持 fail-closed（不執行、使用者看見失敗訊息），`debug_log` 移除 stderr 分支，稽核行僅走 debug sink。recent_user_context 僅取最近 5 則 HistoryEntry::User（舊→新），不含工具結果與助手文字；脈絡以 serde_json 並手動轉義 `<`，`<recent_conversation>` 結束標記只出現一次；`render_args` 同樣轉義 `<`。redact_for_classifier 新增 KEY_IS_VALUE（apikey/password/secret… is <值>，不含 token），並置既有 NAMED/BEARER/TOKEN 規則之後，避免 `Bearer token is missing` 誤判；`password is incorrect` 等純文字錯誤不被 redact 本身碰觸。新增單元測試與 d119 整合測試涵蓋脈絡、遮罩、脫鉤、debug 輸出與 fail-closed 四項驗收。

**備註：**
- merge 平台單記 module_lint OK 1196，swe 工作筆記記 OK 1167，兩者為 baseline 數字不一致，不屬 PR 缺陷；合併時以實際 CI lint 結果為準。
- d119_classifier_context.rs 加了 `#[cfg(target_os = "linux")]`，非 Linux 平台不編譯此整合測試；CI 若在 Linux 執行則不受影響。
