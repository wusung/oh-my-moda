**Task ID:** MAIN-CI-fail-8eead3b2be0d
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 50407244878，commit 8eead3b2be0d5cd27a7ea65d9c9a0aaeae08487d）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB windows-build failure
> CI PASS 50407244878
上次綠的 main push run 之後的 commit（上次綠 4f22a24d9a88）：
- 8eead3b2b Wusung Peng：Merge pull request #360 from wusung/SA-098-swe-20261780
- 92ae5f99e wusung：SA-098: 補齊 Keybindings（REQ-078）：action 目錄、預設合併與 null 解除、chord 解析器、熱載入、/keybindings
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 8eead3b2be0d5cd27a7ea65d9c9a0aaeae08487d --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' 4f22a24d9a88..8eead3b2be0d` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-8eead3b2be0d-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply
