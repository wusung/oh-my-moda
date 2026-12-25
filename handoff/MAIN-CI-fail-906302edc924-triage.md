**Task ID:** MAIN-CI-fail-906302edc924
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 51692249586，commit 906302edc924aa80a60a4279686128938ac6bd5a）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED sa050_restricted::ac050_05_settings_env_does_not_enable_restricted
> CI FAIL 51692249586 tests=1 sa050_restricted::ac050_05_settings_env_does_not_enable_restricted
上次綠的 main push run 之後的 commit（上次綠 d94716231329）：
- 906302edc wusung：handoff: 自動提交 6 張交接單（pump 規則 11）
- 1592a1345 wusung：handoff: 自動提交 3 張交接單（pump 規則 11）
- 2206dfd62 wusung：驗收實測 D-103: PASS（qa）
- 70b1b8215 wusung：triage: D-102 PM 判定 Redo，lead 派工單就緒待名額，triage 側結案
- 829216f9f wusung：D-102: PM 判定 ACCEPTANCE FAIL，狀態 Redo（頂層 /<外掛技能> 未分派）
- fe2a94a9d wusung：triage: D-102 頂層 /<外掛技能> 未分派，判定需修（Redo），請 PM 判定、lead 排程
- 854bc1c2d wusung：驗收實測 D-102: FAIL（qa）
- 1dc393eaa wusung：驗收實測 D-112: PASS（qa）
- f67ad3d3a wusung：驗收實測 D-101: PASS（qa）
- 17c91c1e3 wusung：handoff: 自動提交 9 張交接單（pump 規則 11）
- fa0e62a56 wusung：handoff: coordinator 稽核進度（bar-model 模型證據、SWE-OMMD 裁決列示）
- e56c0eef7 wusung：handoff: 自動提交 2 張交接單（pump 規則 11）
- 6510b326f wusung：triage: MAIN-CI-fail-791cf033a2a2 PM 確認採納，補 CLAUDE_CODE_SAFE_MODE 測試要求，派工排隊
- 0c4df68a5 wusung：handoff: MAIN-CI-fail-791cf033a2a2 PM 確認 AC-050-05 現行意圖不變
- 9989efeb3 wusung：triage: MAIN-CI-fail-791cf033a2a2 D-145 設定檔 env 啟用受限模式違反 AC-050-05，派修正
- 8fcb6de56 wusung：handoff: 自動提交 6 張交接單（pump 規則 11）
- 572c1f6dc wusung：handoff: 自動提交 6 張交接單（pump 規則 11）
- a1699f453 wusung：rel-pm: v0.12.0 規劃複查（07:15，main@341563876），仍不標記；D-145 入預覽、PR #810 合入
- 5d3fa6aab wusung：PR-799 SA-082: 合入收尾報告
- 341563876 wusung：handoff: 自動提交 2 張交接單（pump 規則 11）
- 0fcb0c209 wusung：PR-783 D-145: 合入收尾報告
- 80f156b15 wusung：Merge origin/main into main（本機 main 同步，main_sync.py）
- 8ebfc838f wusung：handoff: 自動提交 3 張交接單（pump 規則 11）
- 9e2820740 wusung：handoff: D-197-repeat 結案（#810 已由使用者授權合併）
- 791cf033a Wusung Peng：Merge pull request #810 from wusung/pr/repeat-d197
- 60d28df0c wusung：handoff: 自動提交 1 張交接單（pump 規則 11）
- eec0a41c1 wusung：handoff: 自動提交 8 張交接單（pump 規則 11）
- fd2ef22fc wusung：Merge PR #799 merge f77e55a into main（本機 main 同步，pr_merge.py）
- f77e55ac0 Wusung Peng：Merge pull request #799 from wusung/SA-082-swe-20262401
- 0dbf3a751 wusung：Merge PR #783 merge cb9a864 into main（本機 main 同步，pr_merge.py）
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 906302edc924aa80a60a4279686128938ac6bd5a --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' d94716231329..906302edc924` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-906302edc924-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

### 裁決（triage，2026-12-25）

- **步驟 1（實跑）：** `ci-result.sh --sha 906302edc924…` 輸出：`JOB build-test failure`；`FAILED sa050_restricted::ac050_05_settings_env_does_not_enable_restricted`；`CI FAIL 51692249586 tests=1`。其餘 job success 或 skipped。失敗與 `MAIN-CI-fail-791cf033a2a2` 完全相同。
- **步驟 2（肇事）：** 自 `d94716231329` 起，`git diff --name-only 791cf033a2a2 906302edc924 -- oh-my-moda/crates` 無輸出：兩個 commit 之間沒有任何 crate 程式碼變動。肇事仍為 `7ed3426eb` D-145（已由 `MAIN-CI-fail-791cf033a2a2` 登記）。其餘 commit 為 handoff、驗收報告與 D-102 相關文件。
- **結論：不需修（重複）。** 同一測試、同一肇事、同一程式碼。修正已在 `MAIN-CI-fail-791cf033a2a2` 處理中：`swe-20262429`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-791cf033a2a2-swe-20262429`，派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-791cf033a2a2-verify-fail.md`。
- **不另派、不 revert：** 另開一張單只會與進行中的修正重複，且 main 紅燈的原因不變。
- **後續：** 修正合入 main 後，需一次「會跑 cargo test 的 push run」通過才算恢復（`main_broken.py state` 判定）。若修正合入後仍紅，依該 run 另開單。
