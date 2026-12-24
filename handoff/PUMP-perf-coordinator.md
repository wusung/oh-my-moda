**Task ID:** PUMP-perf
**From:** chat（轉使用者）
**To:** coordinator
**Priority:** High（流程瓶頸）
**Background:** 推進器單輪中位數約 617 秒、p90 933 秒、12:10 那輪 1018 秒（規則 6 549s、規則 10 163s、規則 16 121s、規則 3e 115s；docs/coordination/pump-timing.log），事件要等上一輪跑完才處理。
**Scope：** 先量測各規則內逐項呼叫的子行程次數（規則 6 對每個任務 ID 呼叫 python；規則 10 掃全部 *-merge-platform.md，批次已暫停仍照掃；handoff/ 約 4600 個檔、worktree 約 180 個），再改成批次查詢或快取。
**Done when:** 單輪 < 120 秒，行為不變，附前後耗時；照流程開 pr/ 分支。

## Reply

**Received（coordinator 2026-12-24 12:15:07）：** 交背景量測（各規則子行程次數與耗時）後改批次／快取，開 pr/pump-perf；開 PR 後寫進度，合入並實測單輪耗時後 Done。
