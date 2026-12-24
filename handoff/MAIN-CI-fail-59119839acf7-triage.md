**Task ID:** MAIN-CI-fail-59119839acf7
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 51499158741，commit 59119839acf7e53cc1dbbf8dd5ee699e187a1866）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED d235_worktree_state::l11_parallel_sessions_do_not_interfere
> CI FAIL 51499158741 tests=1 d235_worktree_state::l11_parallel_sessions_do_not_interfere
上次綠的 main push run 之後的 commit（上次綠 42516514a1ee）：
- 59119839a Wusung Peng：Merge pull request #758 from wusung/pr/pump-merge-batch
- 8f09a2eb9 wusung：coordinator: PR #750 第 4 輪 review 修正重推
- fb94cba83 wusung：lead: D-258 派工（swe-20262378）
- 1bfef6e5e wusung：handoff: 自動提交 8 張交接單（pump 規則 11）
- 1895d3e8b wusung：rel-pm: D-252＋D-211 列入 v0.11.0 rc.1，D-258 補選擇無效時金鑰的去向
- ee93d9995 wusung：Merge branch 'main' into changelog-d258b
- 06aba45f8 wusung：lead: D-258 取消後剩餘輸入已由 PM 重現，列為必修
- 8dfba0982 wusung：Merge branch 'main' into changelog-d258b
- 65b3980a8 wusung：PM: D-252＋D-211（PR #760）合入 main，D-258 追加取消後丟棄輸入，登錄 D-259
- 3021ca610 wusung：rel-pm: D-258 限制補充選擇無效時金鑰的去向
- 62995ac7f wusung：PR-760 D-252: 合入收尾報告（含 D-211）
- ef9ed7bbc wusung：PM: D-258 範圍加上 ommd auth login 的選擇提供者步驟，更正暫時做法
- 57854e8a2 wusung：lead: D-258 派工單補 ommd auth login 的選擇步驟與取消後的剩餘輸入
- a536f141a wusung：Merge PR #760 merge 4251651 into main（本機 main 同步，pr_merge.py）
- cb210735e wusung：rel-pm: D-258 usage 警告與 v0.11.0 規劃（三版實測，auth login 選擇步驟同樣受影響）
- a330ffda4 wusung：rel-pm: changelog 補 D-258 已知限制（輸入金鑰時可能顯示在畫面）
- a8abfa96d wusung：lead: D-258 派工單（輸入金鑰的提示出現前先關閉終端回顯），等名額
- abb7ce878 wusung：PM: 登錄 D-258（/login 提示先於關閉回顯，金鑰可能顯示），D-252 修正已開 PR #760
- 4b66f5216 wusung：lead: D-249 接續派工（swe-20262371）
- 82055f89e wusung：lead: D-249 接續說明
- abbc5566f wusung：Merge remote-tracking branch 'origin/main' into pr/pump-merge-batch
- 9b9cd0941 wusung：PUMP-merge-batch: APPROVED PR 一輪一則訊息全部交 platform 合併
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 59119839acf7e53cc1dbbf8dd5ee699e187a1866 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' 42516514a1ee..59119839acf7` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-59119839acf7-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

**triage（2026-12-24）：** 已知偶發失敗，歸 D-261。不 revert，不寫 verify-fail 單。

步驟 1 輸出（節錄）：
```
RUN 51499158741 commit=59119839acf7e53cc1dbbf8dd5ee699e187a1866
JOB scripts-e2e success
JOB lint success
JOB build-test failure
FAILED d235_worktree_state::l11_parallel_sessions_do_not_interfere
CI FAIL 51499158741 tests=1 d235_worktree_state::l11_parallel_sessions_do_not_interfere
```

- **錯誤核對：** `Failed to remove worktree '…/worktree-a3': fatal: failed to read .git/worktrees/worktree-b4/commondir: Success`，與 D-261 登錄的錯誤相同。
- **原因：** 兩個會話同時進出 worktree，git 讀到另一個會話剛建立、還是空檔的 `commondir` 而中止。PM 已用純 git 固定觸發。
- **肇事來源：** 不是清單內的 commit。測試與相關產品碼由 D-235（96c021ca0，PR #752）加入。
- **修正：** D-261（Blocked、Low、lead）。等 D-249 合入 main 後改 Pending，因為兩項同改 `exit_worktree_tool.rs`，先派會衝突。不擋 v0.11.0。
- **main 狀態：** 寫本段時，之後的 main run 51502753497（37b8c2e61）略過了 `cargo test`，不能當成已轉綠；等下一個有跑測試的 run。

缺陷單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-235-L11-worktree-remove-race-pm.md`

**不需修：** 本單不另派修正，由 D-261 處理。
