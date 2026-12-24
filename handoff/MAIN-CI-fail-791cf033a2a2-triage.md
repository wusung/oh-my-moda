**Task ID:** MAIN-CI-fail-791cf033a2a2
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 51681504631，commit 791cf033a2a2b78a39c592839e0d217eb2060d6b）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED sa050_restricted::ac050_05_settings_env_does_not_enable_restricted
> CI FAIL 51681504631 tests=1 sa050_restricted::ac050_05_settings_env_does_not_enable_restricted
上次綠的 main push run 之後的 commit（上次綠 d94716231329）：
- 791cf033a Wusung Peng：Merge pull request #810 from wusung/pr/repeat-d197
- eec0a41c1 wusung：handoff: 自動提交 8 張交接單（pump 規則 11）
- fd2ef22fc wusung：Merge PR #799 merge f77e55a into main（本機 main 同步，pr_merge.py）
- f77e55ac0 Wusung Peng：Merge pull request #799 from wusung/SA-082-swe-20262401
- 0dbf3a751 wusung：Merge PR #783 merge cb9a864 into main（本機 main 同步，pr_merge.py）
- cb9a864fe Wusung Peng：Merge pull request #783 from wusung/D-145-swe-20262386
- 94279dbee wusung：rel-pm: v0.12.0 規劃複查（06:37，main@d94716231），仍不標記
- f78eb2431 wusung：Merge remote-tracking branch 'origin/main' into pr/repeat-d197
- 6543be69f wusung：CI：新增手動觸發的 repeat-d197 job（D-197 條件 2：7 檔並行連跑 20 輪）
- 8c3e836af wusung：SA-082: --resume 短 ID 解析抽成 resume_candidates，符合 async_main 模組化基準
- 27e327617 wusung：SA-082: Redo --resume 接受 rm 顯示的短 ID
- ae2ca4460 wusung：D-145: 合併 main（只有文件、驗收與流程腳本）
- c65d25e9a wusung：D-145: 合併 main，解決與 D-095、D-266 的衝突
- 7ed3426eb wusung：D-145: 設定檔 env 區段在啟動時套用（階段 A）
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 791cf033a2a2b78a39c592839e0d217eb2060d6b --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' d94716231329..791cf033a2a2` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-791cf033a2a2-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply
