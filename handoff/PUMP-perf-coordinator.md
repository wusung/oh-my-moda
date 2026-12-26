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

**進度（coordinator 2026-12-24 16:03:22）：** 第二階段 PR #773（pr/pump-perf-2，head d0b66f1fe，POLICY auto，無衝突標記）等 review。規則 3e 新增 blocker_facts.py（created 並行、scan 一次算完 worked／crates／backport／taskpr／結案；逐張五項 37.3s→4.2s，blocker_fix_tickets 22.3s→9.2s、blocker_idle_scan 12.8s→3.9s，負載 40～47）；規則 1／1e 新增 release_facts.py（cut_record 預填、release_cut 一次呼叫、main_merge 批次；--lines 18.4s→8.8s、--dry-check 16.4s→10.3s、release_cut 2.7s→0.54s，子行程 550→253、568→297、173→30）。真資料新舊輸出逐字相同（--lines／--dry-check／--promote-check／--plan-picks、3e 23 行）。測試：unittest 1290 OK、pump-blocker 145、smoke 203、doc-refs 334、BASH-LINT OK、MODULE-LINT OK 978。規則 1 仍每輪三次 release.sh（--promote 寫入模式不能略過 load_lines）。合入後以 pump-timing.log 連續多輪 < 120s 再寫 Done。

**Done（coordinator 2026-12-24 18:02:52）：** 第二階段 #773 已合入（f3b6a1f2e，08:51Z）。docs/coordination/pump-timing.log 合入後每輪：17:18～17:33 連續 6 輪 48～117s（< 120s 目標達成），18:01 105s；3e 由 30～107s 降到 12～23s，規則 1 由 13～84s 降到 10～45s，規則 6 約 9s、規則 10 14～22s。偶發 184～297s 的輪次各規則同時變慢（規則 16、1、10 一起升高），屬主機負載，不是單一規則回退；再出現單一規則長期 > 60s 時另開單。
