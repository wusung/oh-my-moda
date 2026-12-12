**Task ID:** PR-66-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-246 的 PR #66（swe 分支 `SA-246-swe-20261244`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 3047bd37da58bfb3f3b44c8cfdda0372eef34201
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-66/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-246 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-246-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-66/PR.diff | 190／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-66/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-66/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `3047bd37da58bfb3f3b44c8cfdda0372eef34201`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-66-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 3047bd37da58bfb3f3b44c8cfdda0372eef34201
**Review：** PASS

SA-246（PR #66，head 3047bd37da58bfb3f3b44c8cfdda0372eef34201）：共 4 檔，190 新增／1 刪除，全部屬任務範圍；未觸及 scripts／hooks／.claude/.github/AGENTS.md，無備份暫存檔、巢狀重複目錄、crates/ 外 .rs 或憑證（自動檢查項目皆無異常）。

對 REQ-246 / FR-246-01～04 的對應：
- FR-246-01：settings.rs 新增 `web_fetch_allow_rules_skip_ask`，serde rename `webFetchAllowRulesSkipAsk`、預設 false。
- FR-246-02：loop_.rs `permission_gate` 在 skip_ask=true 且 WebFetch URL 命中 allow 規則時直接回傳 `Allow`，不受 ask 規則優先序干擾；deny 仍在該區塊的 `evaluate_rules` 中先評估，命中 deny 者落入一般 `decide()` 路徑拒絕，deny 優先未受影響。
- FR-246-03：未命中 allow 者沿用既有權限模式（manual/auto/bypass）詢問或拒絕。
- FR-246-04：`merge_and_validate` 中 managed 層存在時以 managed 為準，使用者不可單方覆寫。

測試覆蓋：loop_/tests.rs 新增 5 條（含 `web_fetch_skip_ask_allow_wins_over_ask_rule`、skip_ask=false 一般模式、Auto 模式）；settings/tests.rs 新增 4 條（default false、parse true、parse false、managed 覆寫）。AC-246-01／AC-246-02 分別由首兩條測試覆蓋。

註記：合併單自稱「未碰 crates/oh-my-moda-config」，實際 diff 確有修改 settings.rs 與其測試，此為實作 FR-246-01 所需，非任務外改動；僅供紀錄，不影響判定。
