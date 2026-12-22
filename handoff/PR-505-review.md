**Task ID:** PR-505-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #505（分支 `pr/dispatch-taskid-check`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 0d3d1f9b54c438b68795ed267dfbdf804dba3459
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-505/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-505/PR.diff | 479／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-505/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-505/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-505/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `0d3d1f9b54c438b68795ed267dfbdf804dba3459`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-505-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 0d3d1f9b54c438b68795ed267dfbdf804dba3459
**Review：** PASS

判定摘要：逐讀完全部 9 檔 diff（新增 scripts/py/dispatch_check.py 與 scripts/tests/test_dispatch_check.py；修改 herdr-prompt-guard.sh、swe-fix-start.sh、swe-redo-start.sh、hooks-test.sh，並同步更新 guards.md、handoff.md、scripts.md reference），全部與 commit 訊息「派工單 Task ID 須在 backlog、引用 REQ 須屬該列（TASKID-REQID-mismatch）」一致。dispatch_check.py 以 Task ID 行（無則以 <ID>-(rel-)swe-<n|ommd>.md 檔名）回查 backlog 第一欄，REQ 比對以 Item 欄＋其餘欄檔名（同號以 slug 区分）、Notes 裸 REQ 不算；BLOCK 附正確 Task ID 提示，herdr-prompt-guard.sh 於 agent prompt／pane send-text（swe-ommd）帶交介接絕對路徑時 fail-closed 攔截，swe-redo-start.sh 不符則不派並記 .redo-<id>，swe-fix-start.sh 僅 --warn-only 警告。測試覆蓋 REQ 編號當 Task ID、同號不同 slug、不在 backlog、豁免 ID、子單 WARN、後綴 ID、檔名回退、## Reply 區段忽略、非派工單不攔截等情境，與實作逐項一致。未發現邏輯錯誤、錯誤被吞、引號／跳脫問題、既有行為刪除、無關改動或防護繞過；checks.md 列出的「moda-master-key」為既有防護規則文件（受保護路徑與 *KEY= 遮蔽說明），非本 PR 引入，亦非憑證外洩。
