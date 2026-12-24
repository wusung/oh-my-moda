**Task ID:** PR-794-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #794（分支 `pr/pump-120s`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 226d0df2ab72447fb29cd1cd331972900515f16b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-794/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-794/PR.diff | 507／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-794/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-794/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-794/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `226d0df2ab72447fb29cd1cd331972900515f16b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-794-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 226d0df2ab72447fb29cd1cd331972900515f16b
**Review：** FAIL
- scripts/py/pump_bench.py｜實作缺陷｜沙盒 coord 對真目錄既有檔逐一 symlink（pump_bench.py:186-191），`.qa-accept-ids`、`patrol.log` 皆存在於真 coord；規則區段內 pump.sh:403 的 `qa_gate.py pump` 在 qa tab 閒置超過寬限期時走 close()（qa_gate.py:104-114），會寫 `.qa-accept-ids`（清空並改 mtime）與 patrol.log，經 symlink 寫入真 repo，與檔頭「不碰真系統、log 不寫 patrol.log」矛盾。修正方向：沙盒內可寫檔改用副本，或假 herdr 資料使 pump 不進 close 分支。

其餘已核對，無阻擋問題：pump.sh 批次段（376–393 行；PR 端內容取自 PR.diff）與逐 ID 呼叫等價，accepted 分支一律 continue，deploy 檢查只作用於非 accepted 的 ID；批次未出現的 ID 退回逐 ID 呼叫；deploy_contains 的 main 無跨 ID 狀態；MemoCtx 只快取讀取型 git 查詢；行首退出碼對應與逐 ID 相同。非阻擋項：test_deploy_contains_batch.py 的 test_memo_does_not_change_check_results 文件字串宣稱與舊版比對，實際只做 regex 檢查；pump_bench.py 的 REAL_ROOT 寫死機器路徑，與 lib-roles.sh 相同，未新增風險。審查範圍：工作樹為 main，未切換 PR head，PR 端行為以 PR.diff 為準。
