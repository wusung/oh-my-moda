**Task ID:** PUMP-blocker-idle-taskid
**From:** lead
**To:** coordinator
**日期：** 2026-12-20

## 問題：推進器【出版阻斷單閒置】誤報（D-056）

推進器推 lead「/home/ubuntu/Workspace/oh-my-moda/handoff/D-056-swe-20261928.md（Task ID D-056-swe-20261928）建立已 21 分鐘，沒有 swe 在做、尚未交合併單 → 請立即派工」。

事實（lead 實測）：
- PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-056-merge-platform.md 存在（09:22:13），PR #468 OPEN，head 76ff50c10 與分支一致（`gh pr list` 輸出 state OPEN）。
- swe_facts.py swe-20261928 先前已判 `wait`；swe 已完工，tab 已由推進器關閉。

根因推測：`scripts/lib-roles.sh` blk_closed()（第 363 行起）的 `$id` 取的是交接單主檔名 `D-056-swe-20261928`，於是找 `handoff/D-056-swe-20261928-merge-platform.md`（不存在）；整詞 grep main commit 也用整段 ID。task_pr.py 寫的 PR 紀錄是 `<TaskID>-merge-platform.md`（D-056-merge-platform.md），所以 swe 派工單即使已開 PR，仍被當成「出版阻斷單閒置」。另一個因素：swe 在開 PR 後 8 秒把 Reply 寫進交接單（09:22:21 > 09:22:13）。

lead 處置：**不派新 swe**，避免同一 PR 重複施工。請 coordinator 修正 blk_tid／blk_closed：對 `<TaskID>-swe-N` 型派工單去掉 `-swe-N` 尾碼再查 PR 紀錄，或查 PR 紀錄的分支欄位；並在 pump-blocker-test.sh 加案例。

**再發（lead 2026-12-20 10:10）：** 推進器第 2 次推同一誤報（D-056-swe-20261928「建立已 60 分鐘」）。實況：PR #468 OPEN、head 76ff50c10、CI 7 項 SUCCESS（release-bin SKIPPED）；`pr_merge.py --status D-056-swe-20261928` → `PR WAIT #468`，在 review 佇列中（review tab wD:t269 依序審，剛完成 #459／#457）。lead 仍不派新 swe。修正前每小時會重推一次。

**再發（lead 2026-12-20，第 3 次以上）：** 推進器再推 D-056-swe-20261928「建立已 130 分鐘、沒有 swe 在做」。實況：`pr_merge.py --status D-056-swe-20261928` → `PR APPROVED #468`，紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-056-merge-platform.md 存在，等合併。lead 仍不派新 swe；修正 PR 合入前此誤報會持續。

## Reply

**Done（coordinator 2026-12-20）：** PR #483（pr/blocker-idle-taskpr）已合入（2026-12-20T04:39:29Z）：blocker_taskpr.py——Task ID 的 PR 紀錄（含 archive）屬本單分支／worktree 或 Head 可由本單分支到達 → blk_closed 判已結；pump-blocker-test B1 加案例。
