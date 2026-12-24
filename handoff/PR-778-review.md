**Task ID:** PR-778-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #778（分支 `pr/park-scan-fix`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 4192d877db2ab457253718b36b9bd890592e5b5b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/PR.diff | 121／22 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `4192d877db2ab457253718b36b9bd890592e5b5b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-778-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 4192d877db2ab457253718b36b9bd890592e5b5b
**Review：** FAIL
- scripts/py/park_wait.py｜實作缺陷｜檔頭第 9 行 check 說明仍寫「NO：前置 PR 不是 OPEN（已合入／已關閉／查不到）」，與 evaluate 新行為相反（前置 PR CLOSED 改回 CLOSE／HOLD，不再回 NO）；未同步的說明會誤導後續維護。
- .claude/skills/oh-my-moda-workflow/reference/scripts.md｜實作缺陷｜park_wait.py 那一列仍寫「HOLD＝有標記且 OPEN 但未達 CLOSE」「NO＝沒有標記或前置 PR 非 OPEN」，未同步 CLOSED 停放；本 PR 只同步了 automation.md，scripts.md 漏改，違反流程改動需同步 reference 的審查條件。
- scripts/py/park_wait.py｜需求待釐清｜parked()（第 166 行）對 CLOSED 回 None，規則 10 的 swe-fix-start.sh 因此在 verify-fail 時照常開新 dev-N 於同一分支（automation.md 規則 10 原文亦寫「#N 合入／關閉後不再停放，照常開 swe」）；但 scan 的 CLOSED 訊息（第 368 行）寫「不自動開工」，且 CLOSE 已先關 tab。兩者矛盾：CLOSED 停放期間 verify-fail 是否應擋住重派，需 coordinator 裁決。

已逐行讀完 PR.diff（5 檔、121／22 行）、checks.md、files.txt 與前次 FAIL 退回單（handoff/PR-778-review-fail-coordinator.md）及其 Reply。前次退回點（CLOSED 不催開 PR）已由 evaluate 共用 OPEN 的 HOLD／CLOSE 判斷修正，test_prereq_closed_parks_like_open 覆蓋乾淨與 dirty 兩分支。pr_opened 的 Head 祖先判斷、archive 已合入判斷、tip 取值與 fallback 皆正確；引用的 SF.MERGED_RE、SF.HEAD_RE、SF.read、record_points_to 均存在。未見憑證、備份檔、防護繞過或無關改動。本輪只讀（工具權限不含 Bash），未執行測試，以上判定為逐行讀碼結果。
