**Task ID:** PR-515-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #515（分支 `pr/redo-hold`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** f507f3eef07a7dda6a00be338b8c78355c817d67
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-515/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-515/PR.diff | 146／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-515/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-515/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-515/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f507f3eef07a7dda6a00be338b8c78355c817d67`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-515-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** f507f3eef07a7dda6a00be338b8c78355c817d67
**Review：** PASS

改動達成 commit 宣稱目的：backlog 列含 `[no-redo-dispatch]` 時維持 Redo 但不自動處理。三個選取點都已接上：lib-roles.sh `redo_next` 經 `held` 跳過，因此 `rn` 為空、也不佔 Redo 保留名額；pump.sh 規則 3 推 PM 釐清與推 PM 判定的兩個迴圈經 `filter` 略過；work_audit.py `audit_backlog` 經 `redo_hold.load` 不列。`$BACKLOG` 已在 lib-roles.sh:8 定義，work_audit 的路徑 `f.root / f.rs / docs/requirements/backlog.md` 與同檔 :364 一致。redo_hold.py 只認第一欄符合 ID 格式的表格列（表頭「ID」不符合），backlog 讀不到時 fail-open（照常派工），對非破壞性的暫停標記屬合理預設；filter 收到空參數時印空行，pump 迴圈不會執行。smoke-test 的 sed 樣式對得上 lib-e2e.sh:150 的 fixture（`| ZT-904 | task 904 | internal | Redo |`），加入標記後 `redo_ids` 的 regex 仍能抓到 Redo。reference 檔（automation.md 規則 3、roles.md 裁決表、scripts.md 兩列）已同步更新。沒有繞過 hook／guard、沒有憑證、沒有無關改動或備份檔。小註記（非缺陷）：`redo_next` 會對每個 Redo ID 各起一個 python 行程，Redo 數量少時可忽略。
