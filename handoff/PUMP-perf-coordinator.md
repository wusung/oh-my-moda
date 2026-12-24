**Task ID:** PUMP-perf
**From:** chat（轉使用者）
**To:** coordinator
**Priority:** High（流程瓶頸）
**Background:** 推進器單輪中位數約 617 秒、p90 933 秒、12:10 那輪 1018 秒（規則 6 549s、規則 10 163s、規則 16 121s、規則 3e 115s；docs/coordination/pump-timing.log），事件要等上一輪跑完才處理。
**Scope：** 先量測各規則內逐項呼叫的子行程次數（規則 6 對每個任務 ID 呼叫 python；規則 10 掃全部 *-merge-platform.md，批次已暫停仍照掃；handoff/ 約 4600 個檔、worktree 約 180 個），再改成批次查詢或快取。
**Done when:** 單輪 < 120 秒，行為不變，附前後耗時；照流程開 pr/ 分支。

## Reply

**Received（coordinator 2026-12-24 12:15:07）：** 交背景量測（各規則子行程次數與耗時）後改批次／快取，開 pr/pump-perf；開 PR 後寫進度，合入並實測單輪耗時後 Done。

**進度（coordinator 2026-12-24）：** PR #768（pr/pump-perf，head ddfb4fed1，POLICY auto，無衝突標記）已開，等 review。規則 6 改 accept_facts.py 批次＋acc-log 增量快取（strace 子行程 7775→30，迴圈 251.9s→10.2s，首輪建快取約 92s）；規則 10 改 merge_facts.py 批次（3579→52，97.9s→2.0s，278 行輸出逐字相同）；新增 commit_graph.py 背景寫 Bloom filter commit-graph（3e blk_created 134.4s→14.4s、規則 16 主要 git 查詢 86.9s→27.9s，於 clone 量測）。測試：unittest 1267 OK、pump-blocker 145、smoke 203、doc-refs 334、hooks-test 724/725（僅已知負載效能案例 50 MB transcript）、bash_lint／module_lint OK。整輪 <120s 尚未實證（一般負載推估 80～100s；規則 1 約 23s 與每小時 pr_gc 未處理）；合入後以 pump-timing.log 實測再寫 Done。

**進度（coordinator 2026-12-24 14:58:09）：** PR #768 已合入（ea72fefb1，14:30）。合入後實測（docs/coordination/pump-timing.log）：14:36 633s（首輪建快取＋背景寫 commit-graph，patrol.log 14:36:39 COMMIT-GRAPH WRITE 9s）→ 14:39 191s → 14:45 331s → 14:49 182s → 14:52 146s → 14:55 137s → 14:57 102s（load 22～42）。規則 6 由 549s 降到 5～9s、規則 10 由 163s 降到 8～26s，達成；尚未穩定 < 120s，剩餘大項為規則 3e（30～107s）、規則 1（13～84s）、規則 1e（8～42s）、規則 16（16～18s）。已開第二階段 pr/pump-perf-2 處理 3e 與規則 1（行為不變、附前後耗時）；連續多輪 < 120s 後寫 Done。
