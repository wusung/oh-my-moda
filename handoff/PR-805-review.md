**Task ID:** PR-805-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #805（分支 `pr/d125-verdict`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 5a5679f56bef17f3dd51e348d568ce5dd3baf6d7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-805/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-805/PR.diff | 318／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-805/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-805/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-805/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `5a5679f56bef17f3dd51e348d568ce5dd3baf6d7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-805-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 5a5679f56bef17f3dd51e348d568ce5dd3baf6d7
**Review：** FAIL
- scripts/tests/test_acc_verdict_version.py｜實作缺陷｜test_e_slot_old_format_heading_hash 以 self.a[:9]（隨機 commit 雜湊前 9 碼）當標題部署 hash；verdict_applies 的 HEX_RE 要求 7–40 位且含 a-f 的 hex 段，前 9 碼全為 0–9 的機率約 1.5%（(10/16)^9），此時舊格式比對失敗、測試隨機誤報。修法：固定 setUp 的 GIT_AUTHOR_DATE／GIT_COMMITTER_DATE，或以固定含 a-f 的 hash 字串取代。
- .claude/skills/oh-my-moda-workflow/reference/lifecycle.md｜實作缺陷｜第 23 行寫判定版本行「新判定必填」，handoff/ACCEPT-procedure-pm.md 範本卻寫「PASS 判定必填」；程式（acc_stale.py pump_verdict）只對 PASS 套用版本閘，FAIL 不受影響。兩份規範的必填範圍不一致，PM 依範本省略 FAIL 的版本行即與 lifecycle 衝突。修法：統一為同一句必填範圍。

核對範圍：acc_stale.py 的 verdict_section、verdict_applies（rc 等值、版本線僅對正式版、新舊格式、fail-closed）、pump_verdict、slot_deps／read_stamp 的例外處理、main() 的 CLI 分派；lib-roles.sh 的 `$STAMP`、`$ROOT` 已定義；deploy_slots.slots 與 deploy_contains.load_stamp 的回傳格式與呼叫端相符；ACCEPT-procedure-pm.md 步驟 4 含判定版本行且位於 ACCEPTANCE 行之前，符合 test_d 的斷言。未發現繞過防護、憑證外洩、備份檔或衝突標記。本審查為唯讀，未執行 test_acc_verdict_version.py 與 test_acc_stale.py，判定依逐行讀碼。
