**Task ID:** MAIN-CI-fail-dd5f92ae3f4c
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 52978702811，commit dd5f92ae3f4c5808d26e03b697f66fd002e57894）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED boot1_default_interactive::positional_prompt_enters_interactive_and_answers
> CI FAIL 52978702811 tests=1 boot1_default_interactive::positional_prompt_enters_interactive_and_answers
上次綠的 main push run 之後的 commit（上次綠 f6b02cfa8a70）：
- dd5f92ae3 wusung：handoff: 自動提交 2 張交接單（pump 規則 11）
- 4db271b3d wusung：PR-1104 D-241: 記錄平台收尾完成
- 6f6dfab24 wusung：backlog 更新：D-241 PR #1104 已合入 main 8f58272cc，等部署驗收
- 24e477190 wusung：PR-1104 D-241: 合入收尾報告
- 8f58272cc wusung：Merge PR #1104 merge cdb94e9 into main（本機 main 同步，pr_merge.py）
- de73f3cc3 wusung：backlog 更新：D-254 改為 In Progress，由 swe-ommd 處理（分支 D-254-swe-20262791），不要再派給 swe-N
- 2bd145966 wusung：handoff: 自動提交 5 張交接單（pump 規則 11）
- cdb94e9fe Wusung Peng：Merge pull request #1104 from wusung/D-241-swe-20262784
- ecef3a8d8 wusung：PR-1103 D-240: 記錄平台收尾完成
- db6266af5 wusung：PR-1103 D-240: 合入收尾報告
- e006970f2 wusung：backlog 更新：D-240 PR #1103 已合入 main f1fa89978，等部署驗收
- f1fa89978 Wusung Peng：Merge pull request #1103 from wusung/D-240-swe-20262783
- 85d45ba63 wusung：handoff: 自動提交 2 張交接單（pump 規則 11）
- b5480f3e3 wusung：backlog 更新：SA-178 第 1 段 PR #1102 合入等部署驗收；SA-346 批次 4a PR #1105 合入等部署驗收、4b SessionEnd 進行中；D-247 修正與測試後由 lead 開 PR，swe-ommd 不需再動
- dfa7e298e wusung：PR-1105 SA-346: 記錄平台收尾完成
- 4aefc0921 wusung：PR-1105 SA-346: 合入收尾報告
- 02cc70687 wusung：handoff: 自動提交 5 張交接單（pump 規則 11）
- 522c07c1b wusung：PR-1102 SA-178: 記錄平台收尾完成
- 1287a4149 wusung：PR-1102 SA-178: 合入收尾報告
- 50f8b9566 wusung：Merge PR #1105 merge 5ac189e into main（本機 main 同步，pr_merge.py）
- 5ac189e94 Wusung Peng：Merge pull request #1105 from wusung/SA-346-swe-20262777
- 9ce3ed124 wusung：Merge PR #1102 merge 9046f1a into main（本機 main 同步，pr_merge.py）
- 9046f1a67 Wusung Peng：Merge pull request #1102 from wusung/SA-178-swe-20262781
- 8a6d1a334 wusung：handoff: 自動提交 4 張交接單（pump 規則 11）
- 4725374ab wusung：deploy: ommd @ 1a4c61b20 (BOOT-3 BOOT-4 CC-ALLTOOLS D-004 D-008 D-009 D-015 D-016 D-018 D-019 D-020 D-021 D-022 D-023 D-025 D-025-swe-ommd-hand
- 49d7b77c1 wusung：Merge branch 'main' into D-241-swe-20262784
- 0bc7e1fc8 wusung：Merge branch 'main' into D-240-swe-20262783
- a6ed4b748 wusung：D-240: 測試的 --session-id 放在子命令之前
- 8d31d9065 wusung：Merge branch 'main' into D-241-swe-20262784
- 4fb7cc447 wusung：D-241: 補供應商跨層測試，更正註解與使用說明
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha dd5f92ae3f4c5808d26e03b697f66fd002e57894 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' f6b02cfa8a70..dd5f92ae3f4c` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-dd5f92ae3f4c-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

### 裁決（triage，2026-12-31）

**不需 revert。根因未查明，只改測試（加診斷），併入 d202／ac08 那張測試單。** 失敗：`boot1_default_interactive::positional_prompt_enters_interactive_and_answers`，預期 1 個 `/v1/messages`、收到 2 個。上次綠 `f6b02cfa8` 之後只有交接單提交，不是任何 PR 造成。分析與下一步見 /home/ubuntu/Workspace/oh-my-moda/handoff/REDO-followup-20261231-triage.md 第 5 項。
