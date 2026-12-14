**Task ID:** PR-130-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #130（分支 `pr/swe-decide-lead`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 4ae5d8515a57c97cda2883b3c4ec0674b4610949
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-130/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-130/PR.diff | 168／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-130/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-130/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-130/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `4ae5d8515a57c97cda2883b3c4ec0674b4610949`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-130-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 4ae5d8515a57c97cda2883b3c4ec0674b4610949
**Review：** PASS

兩 commit（4ae5d851、76838468）逐行審核完畢，符合規則 2 決策單宣稱的目的，未發現阻斷合併的缺陷。

決策機制：4ae5d851 讓 lead_nudge.py queued() 將 `handoff/*-round-limit-lead.md` 中 Reply 區已結（Done／結案／作廢／取消／不需修，CLOSED_RE 與 work_audit.py 一致）的輪數上限單排除於排隊清單；76838468 使 swe 回報「請 lead 裁決／無變更」且分支 0 commit、無未提交改動時，swe_facts.py 以 DECIDE_RE 僅掃描 ## Reply 區回傳 decide（Notes 舊內文不誤判），pump.sh 決定階段不再推 swe，改每 SWE_DECIDE_EVERY（1800s）以 lead_nudge.py 傳給 lead「結案或重派、關 swe tab 釋放名額、依 backlog 優先序自行派工不請示」的單行訊息（tab 由 lead 本身關閉），逾 SWE_DECIDE_ESC（7200s）後每 3600s 以【回覆 coordinator】升級，離開 decide 階段刪計時檔；lead_nudge.py 並列出輪數上限單與等名額修正（verify-fail 僅比 PR 紀錄新者列入）。

參考文件同步：automation.md 規則 2 增補 decide 段落；scripts.md 增補 lead_nudge.py 與 swe_facts decide 欄位；lib-roles.sh 階段欄位與「swe 已滿」說明同步。未改動 crates/、無備份或暫存檔、無衝突標記、無憑證或憑證路徑外洩、未繞過 hooks／git-guard／merge-guard／權限設定。

測試覆蓋：pump-blocker-test.sh B0 新增 decide 接線檢查；scripts/tests/test_lead_nudge.py（queued 排序與已結排除、decide_msg 單行內容、CLI 回傳碼）；scripts/tests/test_swe_facts.py G4 決策判定、G5 lead_nudge 訊息，以及 Reply 區空白仍為 dev 的保護案。以上靜態邏輯與引用（Ctx.handoff、reply_section、pending_count、is_idle）皆與現有程式一致。

非阻斷說明：swe_facts.facts 中 `n == 0 且 handed()`（PR 紀錄比分支票新）會先回 wait 並關 tab，僅在「0 commit 卻已有 PR 紀錄」的極端情境下不進 decide；現有流程以 task_pr.py 開 PR 前必須先 commit，該情境不會發生，不影響本 PR 回報的 swe-20261316／SA-216 場景（0 commit、無 PR 紀錄，Reply 寫「請 lead 裁決」→ decide）。
