**Task ID:** PR-803-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #803（分支 `pr/review-parallel3`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 0bbd32f1c088db69ad9f6f38f50b90a34587746b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/PR.part-01.diff | 931／337 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `0bbd32f1c088db69ad9f6f38f50b90a34587746b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-803-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 0bbd32f1c088db69ad9f6f38f50b90a34587746b
**Review：** FAIL
- scripts/tests/pr-flow-test.sh｜實作缺陷｜第 717 行 J 驗收仍以 grep 比對 pump.sh 舊字串 `review-tab --batch-file "${bf:-}")`；本 PR 把 pump.sh 第 205 行改為 `review-tabs --batch-file "${bf:-}" --panes-stdin)`，舊子字串不再存在，J 比對失敗，scripts-e2e 紅燈。上一輪退回（head ac19f2ccc）已列此項；0bbd32f1c 未改此檔（files.txt 無此檔）。
- .claude/skills/oh-my-moda-workflow/reference/scripts.md｜實作缺陷｜diff 中新增一行合併殘留標記 `||||||| base`，且舊的 review_stuck.py 列（寫 `review_tab 回 abort`，引用已不存在的 `review_tab`）與新列並存，表格列被斷開。上一輪退回已列此項，未修。
- scripts/py/review_slots.py｜實作缺陷｜去重與名額以（PR 編號, head）為鍵，同一 PR 的新 head 可另開分頁；但 review_start.py:123 的審查目錄 `.review/PR-<n>/` 與 `handoff/PR-<n>-review.md` 皆以 PR 編號為鍵，新 head 重建會覆寫舊分頁仍在讀的 diff 與判定單，判定可能綁到錯誤 head 或 Edit 失敗。觸發條件：推新 head 時舊 head 分頁尚未閒置（10c 需 ≥120 秒且閒置才關）。建議：同一 PR 編號只允許一個分頁，新 head 進入時先關閉舊 head 分頁並移除其紀錄；或審查目錄與單檔改為 per head。test_review_slots.py 的 test_same_pr_head 系列把「新 head 可另開」列為預期，需一併改寫。

判定摘要：FAIL。上列三項均為上一輪（head ac19f2ccc）的退回意見，0bbd32f1c 僅補 hooks-test.sh、push-remote-branch-test.sh、test_swe_facts_multi_wt.py 的 fixture 白名單，未處理。其餘核對通過：自動檢查未見衝突標記；憑證命中（scripts/py/pr_lib.py:101、scripts/py/review_start.py:46、scripts/tests/hooks-test.sh:789-790）為偵測規則字串與測試 fixture，不是真實憑證；repo 內 read_rec／review_tab 呼叫點已全部改寫；.review-started 單筆舊格式可由 review_state.parse 讀取。
