**Task ID:** PR-1140-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-346 的 PR #1140（swe 分支 `D-346-swe-20262775`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 4374cf62acaee0238bb0b2322dc612fb70a328e9
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1140/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-346 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-346-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1140/PR.diff | 328／41 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1140/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1140/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `4374cf62acaee0238bb0b2322dc612fb70a328e9`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1140-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 4374cf62acaee0238bb0b2322dc612fb70a328e9
**Review：** PASS

任務 D-346（PR #1140；合併單 handoff/D-346-merge-platform.md）：審查 D-346「沒有人能回答時也執行 PermissionRequest hook」與同併入的 D-348「多個 allow 採最先完成者」，依據 REQ-309 FR-309-13／14 與 OQ-2 裁決。

判定：PASS。與 main 的衝突已以 `git merge main` 解決（head 已含合併解決 commit；唯一衝突檔 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 採 main 版 `mod sa369_catalog`，未改動任務原始邏輯），符合「PR 與 main 不再衝突，可合併」。CI 已於此 head 回報綠燈：oh-my-moda-cli `sa346_` 145 passed（GitHub run 53087008992）、oh-my-moda-hooks `--lib` 255 passed（GitHub run 53087319816），故不以推測性測試失敗列 FAIL。程式邏輯與 FR-309-13 一致：`asks_hook` 不再以 `deny_instead_of_prompting` 與 `prompts == Deny` 閉鎖 hook，改由 `prompts_for_hook` 將 `--permission-prompts none` 遇 ask 規則導向詢問分支；`denyInsteadOfPrompting` 下以 `NeedsPrompt` 先放行給 hook，無核准才以 `denied_instead_of_prompting` 固定訊息拒絕；`auto` 模式不排除 hook（僅 `DontAsk` 與 fail-closed 閉鎖），`DontAsk`／PreToolUse `ask` 偵測與 `someone_answers` 避免無人能回答時開詢問畫面；hooks crate 以 `first_allow` 鎖定完成順序第一個 `allow`（含 `updatedInput`），`deny` 立即終止並優先，警告／失敗／`systemMessage` 仍依設定順序合併；`approve_rewritten` 中分類器未給結果（`ClassifierFailed`）時不給 hook 核准；`may_approve` 繼續剔除關鍵路徑刪除與一律詢問類損失的 hook `allow` 並印警告。新增 `sa346_permission_unattended.rs` 涵蓋 none／denyInstead／auto 六種無人回答情境；既有 `sa346_permission_request.rs` 中已不成立的 `none`＋hook 不執行斷言已移除。未引入 crates/ 外的 .rs、無巢狀重複目錄、無備份／暫存檔、無合併衝突標記、未碰 scripts／hooks／.claude／.github／AGENTS.md、無資源／策略路徑，故不走使用者 GitHub 合併路徑。

**備註：**
- 本審查為靜態讀碼（本環境未執行 cargo build/test），驗收門檻以合併單所載 CI 綠燈為準；未發現可重現的缺陷。
- REQ-309-hook-events.md AC-309-09 列「兩個 `allow` 依序改寫為 `m2`、`m3` → 只執行 `m3`」，與現行 FR-309-13「最先完成者」及本 PR 的 hooks 單元測試文字不完全對齊；此為既存規格文件內部不一致（本 PR 未改動該 REQ 檔），非本 PR 缺陷，建議合入時以 CI 測試為準。
- checks.md 列出的 docs/usage.md:4868 `private-key` 嫌疑為 mTLS 說明文件中的既存詞彙（`CLAUDE_CODE_DISABLE_MTLS_RELOAD_ON_STALE_CONNECTION`），非實際憑證；本 PR 的 usage.md 改動僅約第 3887–3913 列，未碰該行，不列為 FAIL。
