**Task ID:** PR-796-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #796（分支 `pr/proc-hidden`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 9e930308f4bfcc4e044213890005b2016a05db14
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/PR.diff | 525／46 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `9e930308f4bfcc4e044213890005b2016a05db14`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-796-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 9e930308f4bfcc4e044213890005b2016a05db14
**Review：** FAIL
- scripts/py/proc_guard.py｜實作缺陷｜unknowns() 在 proc 列舉失敗時回傳 []，covers 子命令因此 exit 0 且無輸出；檔頭與 scripts.md 規定 covers 失敗須視為全部涵蓋（exit 2）。wt-cleanup.sh 的 `|| UNKCOV=ALL` 只在非零退出時生效，/proc 不可列舉時 D-187 保護整段失效、worktree 可能被刪。sandbox_gc.py、tmp_gc.py 另有 /proc 失敗的 fail-closed 檢查，wt-cleanup.sh 沒有。修正：列舉失敗時 raise 或回 exit 2，並補測試。
- scripts/py/proc_guard.py｜需求待釐清｜無證據的非 ommd 同使用者行程不涵蓋任何路徑（理由：避免系統守護程序造成清理永久停擺），與「不確定就不刪」原則衝突。若此類行程的 cwd 實際在 worktree 內且 PWD／argv 無證據，worktree 仍會被刪。需確認採用哪一種取捨。
- scripts/py/wt_target_gc.py｜需求待釐清｜D-187 覆蓋判定位於 judge 內孤兒 ommd 例外之前。讀不到 exe 的孤兒 ommd 只要 PWD／argv 在 worktree 內即 KEEP，2026-12-23 為解除約 30 個 target/ 常駐所加的例外對這批行程失效。需確認此結果是否為預期（target/ 會保留到行程結束）。

判定依據：改動方向與 commit 宣稱一致（讀不到 /proc 連結的行程不視為閒置，D-187）；reference（scripts.md、automation.md）已同步；未見繞過 hooks、git-guard、merge-guard 或權限設定；未見憑證外洩與備份暫存檔。checks.md 列出的 hooks-test.sh:788–789 的 moda-master-key 不在本 PR diff 內（既有行）。阻擋點僅為第一項（實作缺陷），其餘兩項為設計取捨，不阻擋修正後重推。review tab 為只讀，未執行測試。
