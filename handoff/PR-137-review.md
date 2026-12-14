**Task ID:** PR-137-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #137（分支 `pr/rel-tabs-off`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 7776d8b78605e13ade502446f604eca615cdc5c9
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-137/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-137/PR.diff | 61／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-137/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-137/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-137/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `7776d8b78605e13ade502446f604eca615cdc5c9`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-137-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 7776d8b78605e13ade502446f604eca615cdc5c9
**Review：** PASS

判定摘要：PR #137（pr/rel-tabs-off）預設停用 rel-* 臨時 tab，出版工作改由常駐 triage／pm 處理；兩則 commit 目的均在 diff 中落實。7776d8b7：herdr-prompt-guard.sh `check_rel_cap` 在 `docs/coordination/.pump/rel-tabs-on` 不存在時攔截 `rel-swe-<n>` tab 建立（rel-swe-off）。feef748f：lib-roles.sh 新增 `REL_ON` 依同一旗標檔判定；rel_start.py 預設將 rel-triage／rel-pm push 導向常駐 triage（wD:pF8）／pm（wD:pW），不開 tab，忙碌則回 REL BUSY；swe-fix-start.sh 未開啟旗標時不帶 rel- 前綴，改開一般 swe-<n> 佔一般 swe 名額；三份 skill reference（automation.md 規則 2、release.md cadence、roles.md triage／rel-triage／rel-swe-N）已同步註記預設停用與以建立 rel-tabs-on 恢復。測試同步更新：hooks-test.sh 補預設停用時開 rel-swe 遭攔截並以旗標隔離舊／新行為；pump-blocker-test.sh 補 B5-off（出版線修正單改算功能 swe 名額）；release-e2e.sh C5 改為驗證不建立 rel-triage tab；test_rel_start.py 補 test_disabled_routes_to_resident（推常駐、忙碌不送、不開 tab）。未發現明顯正確性 bug、無關改動、防護繞過、憑證外洩或備份／暫存檔；hooks-test.sh:704-705 的 moda-master-key 為既有測試字串，非本 PR 引入。恢復 rel-* 臨時 tab 時，建立 docs/coordination/.pump/rel-tabs-on 即可。
