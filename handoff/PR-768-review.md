**Task ID:** PR-768-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #768（分支 `pr/pump-perf`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** ddfb4fed1658824966b522fdaa561e93df6d5bc0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-768/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-768/PR.diff | 874／11 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-768/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-768/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-768/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `ddfb4fed1658824966b522fdaa561e93df6d5bc0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-768-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** ddfb4fed1658824966b522fdaa561e93df6d5bc0
**Review：** PASS

摘要：已讀完整份 diff（1071 行），並對照主 tree 的 lib-roles.sh、pump.sh、acc_stale.py、merge_record.py、deploy_picks.py、backlog.py。改動符合 commit 宣稱（規則 6／10 批次查詢、驗收檔 git log 增量快取、commit-graph Bloom filter），未發現阻擋合入的缺陷。本審查為靜態閱讀，沒有執行測試；測試結果以 CI 為準。

規則 10：merge_facts.py 的判定順序與文字同 bash merge_facts／mr_wt；swe-fix-start.sh 執行後清空陣列，其餘合併單退回逐張判定；批次程式失敗時也退回原函式。

規則 6：accept_facts.py 的 fresh／stale 對應 accepted 成立／不成立，none 或缺漏退回 accepted。增量快取只套用於 acc_commits 的查詢（路徑是單一檔案，不是目錄）；merge 對第一親代改到該路徑，或第一親代鏈接不上時重跑完整 git log，與 git 預設歷史簡化一致。

其他：swe_task_ids 改用的 fdfind --format，本機安裝版本 10.3.0 可用；背景 commit_graph.py 不會佔住推進器的鎖（coordinator-watch.sh 以 8>&- 執行 pump.sh）；automation.md、scripts.md 已同步；沒有動到 hooks、guard、權限設定或憑證。

不阻擋的建議：commit_graph.py 寫入失敗時只印 COMMIT-GRAPH FAIL，而 pump.sh 把輸出導向 /dev/null，patrol.log 不會有紀錄。若 git 的 commit-graph.lock 殘留，之後每次寫入都會失敗且無從得知（只影響速度，不影響查詢結果）。後續可在失敗時也記一行 log 並節流。
