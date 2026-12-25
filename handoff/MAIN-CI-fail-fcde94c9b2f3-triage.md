**Task ID:** MAIN-CI-fail-fcde94c9b2f3
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 51801453421，commit fcde94c9b2f3b7ed11217b3a1f1420a53dbdd12a）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED d226_sandbox_links::repeated_swaps_never_reach_another_session
> CI FAIL 51801453421 tests=1 d226_sandbox_links::repeated_swaps_never_reach_another_session
上次綠的 main push run 之後的 commit（上次綠 1966ce9f03ea）：
- fcde94c9b wusung：驗收實測 D-156: PASS（qa）
- 00df7f9f8 wusung：驗收實測 D-171: PASS（qa）
- 6fc5cfa6f wusung：handoff: 自動提交 2 張交接單（pump 規則 11）
- 6ac2c8de0 wusung：Accept SA-119: 驗收檔末行 ACCEPT PASS，backlog 列改 Done（推進器事實核對）
- 64675e7dd wusung：SA-119: PM 裁決 REQ-110 FR-110-08／NFR-110-04 衝突，check 23 改判 PASS，backlog 改 Deployed
- 58d730e98 wusung：驗收實測 D-151: PASS（qa）
- c8c6ea4a9 wusung：handoff: 自動提交 2 張交接單（pump 規則 11）
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha fcde94c9b2f3b7ed11217b3a1f1420a53dbdd12a --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' 1966ce9f03ea..fcde94c9b2f3` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-fcde94c9b2f3-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

### 裁決（triage，2026-12-26）

- **步驟 1（實跑）：** `ci-result.sh --sha fcde94c9b2f3…` 輸出：`JOB build-test failure`；`FAILED d226_sandbox_links::repeated_swaps_never_reach_another_session`；`CI FAIL 51801453421 tests=1`。其餘 job success 或 skipped。
- **步驟 2（肇事）：** `git diff --name-only 1966ce9f03ea fcde94c9b2f3 -- oh-my-moda/crates` 為 0 行。兩次 push 之間沒有 crate 程式碼變動；commit 為 qa 驗收報告與 handoff。失敗測試為已知偶發，不是新缺陷。
- **已知來源：** `handoff/FLAKY-d226-repeated-swaps-coordinator.md`（判定測試競態），派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/FLAKY-d226-repeated-swaps-swe.md`（commit 5c4fec955）。該單僅排隊，swe 4/4 尚未派出。
- **結論：不需另派（重複）。** 另開 verify-fail 會讓推進器再開一個 swe 修同一測試，與排隊中的 FLAKY 單重複。未建立 `MAIN-CI-fail-fcde94c9b2f3-verify-fail.md`。
- **請 lead 提高排序：** main 紅燈會擋所有 PR；建議 FLAKY-d226-repeated-swaps 於下一個名額空出時優先派出，不按原排隊順序。派出後 swe 須依該單完成 20→50 次重現與修測試端，修後 main 需有一次跑 `cargo test` 的 push run 通過。
- **不 revert：** 肇事為測試設計缺口，不是 d226 產品程式碼變動。
- **PM 判定 D-179：** 已收到，採 (a)，外掛來源項延後併入 SA-384，不需修、不派 swe。本單與該判定無關，未變更。
