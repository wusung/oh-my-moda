**Task ID:** PR-803-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #803（分支 `pr/review-parallel3`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 282ca535269b462dee354a77746afc2d539309a7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/PR.part-01.diff | 944／344 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `282ca535269b462dee354a77746afc2d539309a7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-803-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 282ca535269b462dee354a77746afc2d539309a7
**Review：** FAIL
- scripts/py/review_slots.py｜實作缺陷｜reserve 只以 (PR 編號, head) 去重，同一 PR 的舊 head 分頁仍占名額，因此 PR head 在審查中被推新 commit 時，新 head 可在舊分頁未閒置、未判定的窗口內再開一個分頁。審查資料目錄 `docs/coordination/.review/PR-<n>/` 與單 `handoff/PR-<n>-review.md` 只以 PR 編號命名，新 head 的 build（review_start.start）會覆寫舊分頁正在審的檔案（PR.diff、checks.md、單內 Head）；舊分頁的判定可能以覆寫後的 Head 寫回，ticket_verdict 即把它當作新 head 的判定採用，判定與實際審查內容可能不對應。修正：同一 PR 編號已有其他 head 的未結分頁時不預留（或先關舊分頁再開新的）；或審查目錄與單檔改以 PR 編號加 head 命名。
- scripts/py/review_slots.py｜實作缺陷｜reserve 把預留（pane 為 -）超過 300 秒視為失效並剔除；review_start.start 在預留後要 ensure_commit 與 build，耗時超過 300 秒時，另一次 dispatch 可對同一 (PR, head) 再次預留成功，之後原 start 的 bind 以 r._replace 把同一 (PR, head) 的所有紀錄都改成同一 pane，留下同 head 重複紀錄與雙分頁。ticket_verdict 遇到同 head 兩筆即回空（fail closed），該 PR 只能靠 review_stuck 逾時回收。修正：bind 只改自己持有的那一筆（以預留 token 或 epoch 識別），並於 build 期間續約預留。

其餘核對通過：自動檢查列出的敏感路徑與憑證命中皆為既有規則字串（review_start.py:46、pr_lib.py:101）與測試 fixture（hooks-test.sh:789-790），不是真實憑證；未刪既有防護、未繞過 hooks、git-guard、merge-guard 或權限設定；repo 內 read_rec、review_tab 呼叫點與 `.review-started` 讀取處皆已改寫；review_start.py 移除的 fcntl 無其他使用；測試 fixture 白名單已補 review_state.py；pr-flow-test.sh 的 J 接線檢查已改為 review-tabs；reference 檔（automation、lifecycle、roles、scripts）與程式行為一致。未發現需求待釐清項目。
