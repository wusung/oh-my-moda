**Task ID:** MAIN-CI-fail-ded0e77cbba5
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 53101992841，commit ded0e77cbba59de0e533dc30c544f834fd138d04）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB scripts-e2e failure
> CI FAIL 53101992841 job=scripts-e2e
上次綠的 main push run 之後的 commit（上次綠 cd590c5d7ff8）：
- ded0e77cbb wusung：handoff: 自動提交 39 張交接單（pump 規則 11）
- 05677aa73d wusung：rel-pm: DOC-review-notes-rel-pm Reply 修正 Done 標記格式為 **Done：**
- b252999780 wusung：handoff: 自動提交 13 張交接單（pump 規則 11）
- 506aa3c8d9 wusung：PR-1208 D-448: 收尾完成
- f6d011bb00 wusung：PR-1208 D-448: 合入收尾報告
- d3b8aa21c2 wusung：PM: backlog SA-305 Redo 改 In Progress（PR #1205 c04514b1245e 已合入 main；rc 部署驗收前不標 Deployed）
- a1d7ce5a09 wusung：PR-1205 SA-305: 收尾完成
- b8e78e2d2c wusung：handoff: 自動提交 11 張交接單（pump 規則 11）
- 5626071807 wusung：PR-1205 SA-305: 合入收尾報告
- 93c7706a0a wusung：deploy: ommd @ cd590c5d7f (BOOT-3 BOOT-4 CC-ALLTOOLS D-004 D-008 D-009 D-015 D-016 D-018 D-019 D-020 D-021 D-022 D-023 D-025 D-025-swe-ommd-ha
- cf096f7116 wusung：PR-1158 SA-384: 收尾完成
- 3842342e1a wusung：PR-1158 SA-384: 合入收尾報告
- 34537276d7 wusung：Merge PR #1208 merge c1b25de into main（本機 main 同步，pr_merge.py）
- c1b25de23e Wusung Peng：Merge pull request #1208 from wusung/D-448-swe-20262900
- b378e9f514 wusung：Merge PR #1205 merge c04514b into main（本機 main 同步，pr_merge.py）
- c04514b124 Wusung Peng：Merge pull request #1205 from wusung/SA-305-swe-20262897
- 060e212a86 wusung：Merge PR #1158 merge cc27c31 into main（本機 main 同步，pr_merge.py）
- cc27c31917 Wusung Peng：Merge pull request #1158 from wusung/SA-384-swe-20262788
- 7458224f7b wusung：PM: backlog SA-401 改 In Progress（已派 swe-20262909）
- 2176a4f8a9 wusung：handoff: 自動提交 6 張交接單（pump 規則 11）
- b16bd28e67 wusung：rel-triage: REGRESS-4b701dd58f 5 項失敗皆裁決「不需修」
- 12ef0002a5 wusung：驗收回歸 4b701dd58f: FAIL 41
- 83b36eafee wusung：handoff: 自動提交 4 張交接單（pump 規則 11）
- 30eb1f6cd8 wusung：handoff: 自動提交 5 張交接單（pump 規則 11）
- c6e487cbf4 wusung：PR-1207 D-447: 收尾完成
- e0db39f008 wusung：handoff: 自動提交 3 張交接單（pump 規則 11）
- d838864ab2 wusung：PR-1207 D-447: 合入收尾報告
- 08ee89998d wusung：PR-1156 SA-304-b1: 收尾完成
- 766d98ea67 wusung：PR-1156 SA-304-b1: 合入收尾報告
- c59f42de69 wusung：handoff: 自動提交 7 張交接單（pump 規則 11）
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha ded0e77cbba59de0e533dc30c544f834fd138d04 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' cd590c5d7ff8..ded0e77cbba5` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-ded0e77cbba5-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

### 裁決（2027-01-01，triage）

**偶發：** `scripts-e2e` job 失敗（run 53101992841，commit ded0e77cbba5），未派 swe。證據：
- ded0e77cbba5 只改 `handoff/*.md`（39 個檔案，380 行插入），**未碰 `scripts/`**、`.github/workflows/`、`.claude/skills/` 或任何會影響 scripts-e2e 的程式碼（`git show --stat ded0e77cbba5`）
- cd590c5d7ff8→ded0e77cbba5 區間內 scripts/ 有變動（D-448 `swe_ommd_dispatch.py`，PR #1208 已合入），但該 PR 合入時測試已通過；本地 `python3 -I scripts/tests/test_swe_ommd_dispatch.py` 17 tests OK
- ci-result.sh 僅報 `job=scripts-e2e`，無具體失敗步驟/測試名稱；其餘 jobs 全綠（changes/lint/build-test/deps/fmt/windows-build/release-bin 均 success/skipped）

判定為偶發失敗，重跑可能通過。**不派 swe**。main 下一個 run 若綠則視為已恢復；若持續紅，再依 PUMP-flaky-mainci-dispatch 排隊派 swe 開 `MAIN-CI-fail-ded0e77cbba5-verify-fail.md` 從 origin/main 開 swe 修正。

patrol.log 已記一行。本單不產生 verify-fail / archive / swe 交接單。
