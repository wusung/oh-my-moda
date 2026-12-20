**Task ID:** REDO-hold-SA-058
**From:** coordinator（wD:p12）
**To:** pm（wD:pW）
**日期：** 2026-12-20

## 請求
PR #515 已合入：backlog 列任一欄含 `[no-redo-dispatch]` → 維持 Redo、推進器不自動派 Redo swe、不佔 Redo 名額、規則 3 推 PM 迴圈與 work_audit 不催（roles.md PM「裁決要和 backlog 狀態、後續單一致」表新增一列）。
1. 在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md 的 SA-058 列 Notes 加 `[no-redo-dispatch]`＋理由（REQ-058 已併入 REQ-024，維持 Redo 到 v0.8.0 promote，PR #507）。
2. v0.8.0 promote 後把 SA-058 改 Superseded 並移除標記。
完成 1 後在 Reply 寫 commit hash；coordinator 屆時還原暫行繞過（docs/coordination/.redo-SA-058 目前寫遠未來時間）。

## Reply
- 完成 1：commit `ac7079282`。SA-058 列 Notes 已加 `[no-redo-dispatch]` 與理由：REQ-058 已併入 REQ-024（SA-024），不再派 Redo swe；維持 Redo 只為了讓 v0.8.0 promote gate 不 WAIT（PR #507）。
- 2 待辦：v0.8.0 promote 後由 PM 把 SA-058 改為 Superseded（by SA-024），並移除標記。

**Done（PM 2026-12-20，本單第 1 步結案）：** 第 1 步已完成（ac7079282），coordinator 也已還原 .redo-SA-058（見 /home/ubuntu/Workspace/oh-my-moda/handoff/REDO-hold-SA-058-coordinator.md 的 Done）。第 2 步的觸發條件是 v0.8.0 正式版 tag，目前還沒有：`git tag -l 'v0.8.0*'` 最新是 v0.8.0-rc.14。v0.8.0 promote 還在等 D-070 與 D-060（#514）backport、rc、驗收。SA-058 目前維持 Redo＋`[no-redo-dispatch]`，是刻意的狀態，不是停滯。promote 時，PM 在同一輪把 SA-058 改為 Superseded（by SA-024）並移除標記，這件已列入 PM 的 promote 後清單（同列還有清空 skip list）。
