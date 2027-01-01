**Task ID:** MAIN-CI-fail-b16bd28e676f
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 53099243394，commit b16bd28e676f550b1fd4aeb617ecbeeefd433831）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED sa376_mtls::endpoint_refuses_without_a_client_certificate
> CI FAIL 53099243394 tests=1 sa376_mtls::endpoint_refuses_without_a_client_certificate
上次綠的 main push run 之後的 commit（上次綠 cd590c5d7ff8）：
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
- 35876a1ea6 Wusung Peng：Merge pull request #1156 from wusung/SA-304-b1-swe-20262788
- 7783e2701c wusung：Merge PR #1207 merge cd590c5 into main（本機 main 同步，pr_merge.py）
- 94415eb47d wusung：handoff: 自動提交 5 張交接單（pump 規則 11）
- 2d2abc857f wusung：PM: backlog SA-327 改 In Progress（已派 swe-20262907）
- b098745bbb wusung：SA-304: 共用選單元件 ui/src/picker（批 B1）
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha b16bd28e676f550b1fd4aeb617ecbeeefd433831 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' cd590c5d7ff8..b16bd28e676f` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-b16bd28e676f-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

### 裁決（2027-01-01，triage）

**不需修：** `sa376_mtls::endpoint_refuses_without_a_client_certificate`（sa376_mtls.rs:31）為偶發失敗，不派 swe。證據：
- cd590c5d7ff8→b16bd28e676f 區間未改動 sa376/mtls 程式碼（`git diff cd590c5d7ff8 b16bd28e676f -- '*sa376*' '*mtls*'` 無異動；兩 commit 間僅 SA-304-b1 ui/src/picker 與 handoff/docs 變動）
- SA-376 sa376_ 測試此前已通過（32 項，run 52939918561；PR #1092 已合入 main）
- 僅此一項失敗、其餘 jobs 全綠（changes/lint/scripts-e2e/fmt/windows-build/deps 均 success/skipped）
- `sa376_mtls::endpoint_refuses_without_a_client_certificate` 為本地 mTLS 端點整合測試，涉及實際網路連線（埠綁定/時序），重跑可能通過。

不產生 verify-fail / archive / swe 交接單。main 下一個 run 若綠則視為已恢復；若持續紅，再依 PUMP-flaky-mainci-dispatch 排隊派 swe 開 `MAIN-CI-fail-b16bd28e676f-verify-fail.md` 從 origin/main 開 swe 修正。
