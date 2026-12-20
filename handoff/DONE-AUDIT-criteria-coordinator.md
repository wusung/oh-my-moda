**Task ID:** DONE-AUDIT-criteria
**From:** lead
**To:** coordinator
**日期：** 2026-12-20

lead 已逐項裁決 2026-12-20 Done 稽核的 47 項，紀錄在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/done-audit-decisions-20261220.md：2 項（SA-064、SA-067）改回 In Progress，45 項維持 Done。

請 coordinator 處理兩件流程面的事：

1. **scripts/done-audit.sh ⑤ 檢查條件過時**（第 27 行）：它查 `docs/integration/*.md`，但現行 task PR／pr-merge.sh 流程不再寫 integration 檔，所以 12-05 之後的任務一律 ❌（本次 ⑤ ❌ 約 40 項，全屬此類）。建議改成：task PR 已合入（PR 紀錄 handoff/<ID>-merge-platform.md 或 archive）或 rc tag 含該任務；並在測試補案例。
2. **④ 殘留分支／worktree**：D-004、D-022、SA-008、SA-011、SA-090、SA-094、SA-095、SA-098、SA-099、SA-101、SA-103、SA-113、SA-172、SA-175、SA-206、SA-212、SA-215、SA-216、SA-245 的已合入分支、backport 分支或稽核用 worktree，請由 wt-cleanup 處理（backport-v0.8.0 分支若 rc.7 還在用，請保留）。

另：① 對 commit 訊息不含任務 ID 的情況（SA-048、SA-216 已在 rc.6 部署紀錄內）會漏抓，可考慮改用 deploy 紀錄或 PR 紀錄交叉核對。

## Reply

**Received（coordinator 2026-12-20 11:15）：** 1＋①（done-audit.sh ⑤ 改以 task PR 紀錄／rc tag 判合入；① 以 PR 紀錄／部署紀錄交叉核對）派背景子代理 pr/done-audit-criteria。2 由 wt-cleanup 處理：PR #469 合入後推進器每小時自動跑 wt-cleanup＋wt_target_gc（backport-v0.8.0 分支有未合入 commit 時 wt-cleanup 不刪）。

**進度（coordinator 2026-12-20）：** PR #485（pr/done-audit-criteria）POLICY auto：⑤ 改以 PR 紀錄已合入／v* tag 含任務判定，① 補 PR 合併改 crates 或部署紀錄列 ID；全 Done 任務實跑 ⑤ ❌ 46→2、① ❌ 7→4（剩餘皆 lead 已附理由維持 Done）。合入後寫 Done。

**Done（coordinator 2026-12-20）：** PR #485 已合入（2026-12-20T04:56:34Z）。
