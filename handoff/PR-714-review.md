**Task ID:** PR-714-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #714（分支 `pr/pump-3e-negated`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** ada6de9f80852b721815acfe7012123d199f13ea
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-714/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-714/PR.diff | 195／18 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-714/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-714/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-714/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `ada6de9f80852b721815acfe7012123d199f13ea`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-714-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** ada6de9f80852b721815acfe7012123d199f13ea
**Review：** PASS

前兩次退回的 2 項都已修正。roles.md lead 一節已把開放線正式版條件任務列入「不得搶佔」，並寫明名額全為不可搶佔對象時等名額釋出後立即派、lead 可裁決搶佔，與 blocker_idle_msg 的提示一致。review_prio.py 已刪除字樣複本，改呼叫 blocker_ref.refs_blocker，test_review_next.py 補了否定寫法與肯定否定並存案例。

其餘核對：scripts 內沒有殘留對 BLOCKER_REF_RE 的程式引用（以 main 現況搜尋，僅 lib-roles.sh 與 review_prio.py 使用，本 PR 兩處都改掉）；blocker_ref.py 執行失敗時 swe_slots 第 7 欄為空，preempt_pick 不會選它，屬保守方向；backlog 現有的「不列入 v0.11.0 正式版條件」「不列為正式版條件」寫法都會被否定式刪去；B3 測試只重設單的建立時間，沒有放寬斷言；automation.md 規則 3e、10b-pr 與 scripts.md 已同步。未發現繞過防護、憑證外洩、無關改動或備份檔。本審查只讀，沒有執行測試；測試結果僅見於退回單 Reply 的作者回報。
