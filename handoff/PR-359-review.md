**Task ID:** PR-359-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-104 的 PR #359（swe 分支 `SA-104-swe-20261779`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c0dad5d59f8663db3cb3bf7eabb31f503315a762
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-359/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-104 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-104-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-359/PR.diff | 225／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-359/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-359/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `c0dad5d59f8663db3cb3bf7eabb31f503315a762`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-359-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** c0dad5d59f8663db3cb3bf7eabb31f503315a762
**Review：** PASS

SA-104：PR #359 僅移植 PR #340 的清理與測試，不碰主體邏輯（主體已由 PR #333 併入 main）。七個頂層子命令（agents/attach/logs/stop/kill/rm/respawn）刪除未使用的 `let store`，仍只做分派，行為不變；commands/background 新增 6 項 store 單元測試（皆用 TempDir，不觸碰真實 ~/.moda），tests/sa104_background_flow.rs 新增 5 項透過真實 ommd binary 的整合測試，涵蓋 AC-104-01～06；NFR-104-02 的錯誤路徑與既有 tests/agents.rs 中 6 項並列。AC-104-02「恢復互動」、AC-104-03「實際日誌內容」與 NFR-104-03 經 merge-platform 文件明確排除本任務範圍（歸屬 REQ-062 背景執行基礎），非驗收缺漏。store.find 已讀實作：空白參照回 None、短 ID/UUID/名稱前綴解析正確、名稱匹配不區分大小寫，與新單元測試斷言一致；新測試檔的 `mod common;` 可解析至既有 tests/common/mod.rs。自動檢查：無巢狀重複目錄、無備份/暫存檔、無衝突標記、未改 scripts/hooks/.claude/.github/AGENTS.md、無資源/策略路徑、無憑證；新測試檔避開 .gitignore `logs/` 規則，不重蹈 PR #340 CI 測試編譯失敗根因。本地驗證依 merge-platform 文件：cargo check --workspace --tests EXIT 0，cargo test --workspace --no-fail-fast 1063 passed / 0 failed，module_lint OK。無缺陷，判定可合併。
