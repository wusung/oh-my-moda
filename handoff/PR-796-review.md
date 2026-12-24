**Task ID:** PR-796-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #796（分支 `pr/proc-hidden`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 7c2f27fb57289dcff5d43fead2a37f79fb578595
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/PR.diff | 532／47 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `7c2f27fb57289dcff5d43fead2a37f79fb578595`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-796-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 7c2f27fb57289dcff5d43fead2a37f79fb578595
**Review：** FAIL
- scripts/py/wt_target_gc.py｜需求待釐清｜judge() 先以 PG.covering(facts.unk) KEEP，早於 busy_procs 的孤兒 ommd 例外；D-187 後 ommd 的 exe 恆讀不到，原依 exe 判定的孤兒例外對它失效。無證據的 ommd（例：只有 cmdline `ommd --interactive`、無 PWD）會讓 target、sandbox_gc、tmp_gc、wt-cleanup 全部 KEEP，與 2026-12-23 孤兒例外要解的「target/ 永遠 KEEP」相反；wt_target_gc.py 文件頭未同步此順序。需裁決：無證據 ommd 是否維持全域涵蓋，或孤兒 ommd（ppid=1、無 pane）改以證據定位。
- scripts/py/proc_guard.py｜需求待釐清｜probe() 的證據取自 /proc/<pid>/environ（PWD、OLDPWD、TMPDIR）與 argv，為行程啟動時快照，行程自行 chdir 後不更新。有非空證據但不指向實際所在 worktree 時（例：PWD＝repo 根），covers() 不涵蓋該 worktree，清理仍可刪其下目錄，與 lifecycle §7「不確定就不刪」不一致。需裁決：是否接受此殘餘風險並寫入文件，或改為只要 ommd 證據未排除該 worktree 即涵蓋。

已完整讀完 PR.diff（1097 行）與 checks.md、files.txt。未發現明確實作缺陷（測試期望與程式碼一致；reference 文件 scripts.md、lifecycle.md、automation.md 已同步 D-187 分類）。checks.md 列的 scripts/tests/hooks-test.sh:789-790 為既有的負面測試樣本，未在本 PR diff 內，非本 PR 引入。兩項需求待釐清需 coordinator 裁決後重推。
