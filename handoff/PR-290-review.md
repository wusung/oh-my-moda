**Task ID:** PR-290-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #290（分支 `pr/release-backport-exclude`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 5c46da8ce31445c9cb2e778dbf980ada7a0173c2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-290/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-290/PR.diff | 219／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-290/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-290/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-290/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `5c46da8ce31445c9cb2e778dbf980ada7a0173c2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-290-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

審查摘要：本 PR 將「計畫排除任務的 revert 衝突時，以分支上已解衝突的 backport 取代原 revert」納入 release.sh，並新增 scripts/py/backport_cover.py 做 cover/keep 篩選。逐項核對：backport_cover.py 以 TaskID 或 main 合併 sha 前綴比對 REVS，並以 git merge-base --is-ancestor 確認合併為登記時 main（tip 來自 BPREG 第 5 欄）的祖先，符合「登記之後才合入 main 的合併不算」；keep 以 - 欄位移除已被取代的 REVERT 行，不重複還原。release.sh 封存後分支已刪時以登記 head^{commit} 合併，apply_items 合併 backport 時以 This reverts commit <本線承載 commit> 寫入合併訊息、從 NEWM 移除該 main 合併、--plan-picks 顯示「（含 revert）」；衝突失敗訊息補回 backport-register.sh <sha> <版> … --seal 的補救路徑。reference/release.md 與 scripts.md 的說明與新增 rows 與行為一致；scripts/tests/release-e2e.sh RX 段與 scripts/tests/test_backport_cover.py 邏輯與上述實作對應。未發現正確性 bug、憑證外洩、防護繞過、刪除既有行為或無關改動；暫存/備份檔與衝突標記皆無。

**Head：** 5c46da8ce31445c9cb2e778dbf980ada7a0173c2
**Review：** PASS
