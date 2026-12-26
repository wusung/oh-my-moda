**Task ID:** PR-535-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-111 的 PR #535（swe 分支 `SA-111-swe-20262057`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8677864196ea7246f68e7d1c5683a93864b3083a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-535/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-111 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-111-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-535/PR.diff | 808／58 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-535/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-535/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `8677864196ea7246f68e7d1c5683a93864b3083a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-535-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8677864196ea7246f68e7d1c5683a93864b3083a
**Review：** PASS

審查摘要（PASS 依據）：
1. 需求／驗收條件相符性：AC-092-01～05 與 REQ-092（FR-092-01／02／03／04／06）皆已對應實作。`auto_recap.rs` 以 `armed()`／`on_focus_return()` 搭配 `commands::recap::should_show_auto_recap` 做 ≥3 回合、閒置 ≥3 分、`sessionRecap` 開啟、never-twice-in-a-row 四道門檻；終端回焦點且編輯框為空時顯示一行 `※ recap: …`（`AUTO_RECAP_PREFIX`）；`<3 回合`、`閒置未足`、`sessionRecap off` 均不顯示，並有 `auto_recap/tests.rs` 與 `line_edit/tests.rs` 覆蓋。`/config sessionRecap on|off` 由 `recap.rs` `config_command` 與 `config/session_recap.rs` 做設定層讀寫並持久化；`-p` 非互動路徑不進入焦點監看（`watch_idle_focus` 要求 stdin/stdout 為終端），故不出現自動 recap。FR-092-05（Slack／Teams／雲端排程來源僅回 notice）由 merge 單列為範圍外，並說明可依 REQ-090 相依略過，本判定不列為缺陷。
2. 缺陷與相關檢查（均未發現問題）：無明顯正確性 bug（無邏輯錯誤、未對使用者輸入 unwrap、無吞錯）；未刪除既有行為（AutoRecap 從 `interactive.rs` 遷入 `auto_recap.rs`，行為保留；`recap.rs` 僅移除 `allow(dead_code)` 並被新模組複用）；無與任務無關改動（14 改檔皆屬 session recap 功能，`scripts/module-baseline.json` 僅修正 `interactive_loop` 行數基線）；未改 scripts／hooks 行為；無備份／暫存檔、無巢狀重複目錄、無 `crates/` 外 `.rs`、無憑證、無衝突標記；`handoff/` 未異動（task PR 不得動 handoff/）。
3. 注意：CI build／test／lint 與 merge-guard 最終判定由腳本另行執行，本判定不替代 CI 結果（merge 單同註「CI 仍為最終判定」）。
