**Task ID:** PR-609-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-180 的 PR #609（swe 分支 `SA-180-swe-20262216`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2daae3400648864b3000ff63e1f778c69cab3be7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-609/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-180 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-609/PR.diff | 342／84 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-609/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-609/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `2daae3400648864b3000ff63e1f778c69cab3be7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-609-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 2daae3400648864b3000ff63e1f778c69cab3be7
**Review：** PASS

摘要（靜態讀碼，未執行測試）：退回項 #1b 與 #3c 的修正符合 REQ-180，未發現實作缺陷。

#1b（AC-180-01）：`permission_gate` 改以 `primary_model_name()` 作為分類器預設模型，取自 loop 實際使用的模型實例，因此 `--model` 與 `/model` 切換都會反映，不再送出空字串。端對端測試不設 `OMMD_MODEL`，能測到原本的漏讀。

#3c（AC-180-03）：`load_with_report` 解析 managed、custom、user 三層的 `env` 區塊，順序與 `candidate_settings_paths()` 的高到低一致，也遵守 `OMMD_SETTING_SOURCES`。專案層與 local 層不採用，safe mode 提早返回而不讀檔，兩者都有測試。

優先序：本 PR 維持 shell 優先於 settings `env`。REQ-180 已於 2026-12-23 改為 settings `env` 優先，但明訂由 D-145 實作與驗收，不計入 SA-180，故不列為缺陷。

合併注意：D-125 已在 main，本分支的 `classifier.rs` 仍有「空白回應視為放行」與測試 `classify_empty_text_is_allow_d105`，兩者都不是本 PR 新增。`classifier/tests.rs` 的新測試緊接在 main 已刪除的該測試之後，預期會有合併衝突（未實際試合併）。解衝突時須採用 D-125 的版本，只保留 `pick_model_precedence_and_ignored_reason`，不得帶回放行行為；head 變更後需重新審查。

範圍：`settings.rs` 四處 serde 屬性合併為等價寫法，無行為變更；沒有 scripts／hooks 改動、備份檔或憑證。#4b 與 #7 未改碼，依 PR 說明留待部署版重驗。
