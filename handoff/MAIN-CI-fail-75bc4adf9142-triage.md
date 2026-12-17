**Task ID:** MAIN-CI-fail-75bc4adf9142
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 50114627129，commit 75bc4adf9142d99fdb3604904c69d02faa7c0272）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB windows-build failure
> CI PASS 50114627129
上次綠的 main push run 之後的 commit（上次綠 ac93911c1695）：
- 75bc4adf9 Wusung Peng：Merge pull request #293 from wusung/pr/blocker-sealed-done
- 2625c4ae7 wusung：pump 規則 3e：backport 出版阻斷單在分支已封存或同分支有新派工單時視為已結
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 75bc4adf9142d99fdb3604904c69d02faa7c0272 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' ac93911c1695..75bc4adf9142` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-75bc4adf9142-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

**不需修：** CI 最終 PASS（run 50114627129，commit 75bc4adf9142），僅 windows-build 失敗（非阻塞 job，不擋出版與合併），其餘 changes/deps/build-test/scripts-e2e/fmt/lint 均 success。肇事 commits 為 75bc4adf9（Merge PR #293，backport 出版阻斷單）與 2625c4ae7（pump 規則 3e），均為 handoff/ 文件自動提交，不涉及程式碼變更，不需 revert 或修正。與 9f305ebe7ade、4e3e77c4c1e7 等先前同模式 MAIN-CI-fail 裁決一致。