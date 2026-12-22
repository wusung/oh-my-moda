**Task ID:** MAIN-CI-fail-76e62cc69c36
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 51135902829，commit 76e62cc69c36024ddf9209e1b42a598e6e23d332）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB lint failure
> CI FAIL 51135902829 job=lint
上次綠的 main push run 之後的 commit（上次綠 bbed8f7ff6ca）：
- 76e62cc69 wusung：release: v0.10.0-rc.3（release/v0.10.0 @ 210630c）PASS（D-065 D-070 D-079 D-083 D-084 D-085 D-088 D-092 D-094 D-095 D-096 D-100 D-105 SA-130 SA-21
- 2b7cef936 wusung：deploy: ommd @ 210630c58 (D-065 D-070 D-079 D-083 D-084 D-085 D-088 D-092 D-094 D-095 D-096 D-100 D-105 SA-130 SA-210)
- 692ff06ad wusung：D-137: v0.9.0-rc.8 驗收實測 PASS（qa，46 PASS／0 FAIL）
- 750f4cb0c wusung：D-052: v0.9.0-rc.8 重驗 PASS（qa，9 PASS／0 FAIL）
- 9b8971558 wusung：D-086: v0.9.0-rc.8 重驗 PASS（qa，16 PASS／0 FAIL）
- 1973c397c wusung：handoff: 自動提交 6 張交接單（pump 規則 11）
- 7146ea82d wusung：rel-pm: v0.11.0 規劃核對，SA-305 移出排除；D-077 撤回會衝突，開單修出版腳本
- c33875142 wusung：qa: SA-095 模型遵循度改為只記錄，新增互動 /output-style（1d）
- c7a4f4a9b wusung：lead: DEPLOYED-PRECHECK-side-slot 補 SA-064、D-137 誤報實例
- 587a95b62 wusung：release plan: 自動版號 排除 SA-303 D-077
- 953ee64eb wusung：Merge PR #605 merge 2a608ac into main（本機 main 同步，pr_merge.py）
- 2a608aca6 Wusung Peng：Merge pull request #605 from wusung/SA-305-swe-20262211
- ca291b851 wusung：pm: v0.9.0-rc.8 已部署，D-137、SA-064 標 Deployed，開始第二段驗收
- b4fe3aaa3 wusung：release: v0.9.0-rc.8（release/v0.9.0 @ a10d154）PASS（CC-ALLTOOLS D-008 D-009 D-021 D-025-swe-ommd-handoff-execution-defect D-030 D-031 D-039 D-04
- a26517541 wusung：deploy: ommd @ a10d154f3 (CC-ALLTOOLS D-008 D-009 D-021 D-025-swe-ommd-handoff-execution-defect D-030 D-031 D-039 D-043 D-044 D-045 D-050 D-052
- 067230fdd wusung：sa: REQ-075 AC-075-06 改以送出的 system prompt 判定（PM 裁決）
- fc531a6c2 wusung：pm: SA-095 腳本單補 HTTP 429 重試與判定規則
- c5d8720f3 wusung：handoff: 自動提交 8 張交接單（pump 規則 11）
- 910e8ff6d wusung：sa: REQ-075 AC-075-01、AC-075-03 改以送出的 system prompt 判定（PM 裁決）
- a32d8d30b wusung：pm: SA-095 模型遵循度不作為判定條件，交 qa 改腳本
- ea891abed wusung：SA-305: 還原 loop_.rs 模組化基準為 main 的值，修正合併後 lint 超標
- 67414b1dd wusung：Merge branch 'main' into SA-305-swe-20262211
- bb2adfbb6 wusung：SA-305: MCP 工具分頁、命名、衝突、list_changed 與 resources 工具
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 76e62cc69c36024ddf9209e1b42a598e6e23d332 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' bbed8f7ff6ca..76e62cc69c36` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-76e62cc69c36-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

**triage 裁決（2026-12-23）：修正，不 revert。** 派出：/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-76e62cc69c36-verify-fail.md（推進器規則 10 開 swe）

- **Step 1：** `CI FAIL 51135902829 job=lint`；scripts-e2e、fmt、deps、windows-build、build-test 皆 success（build-test 因只改文件而略過 cargo test）。log 為 `MODULE-LINT FAIL 1`，本機重跑相同：`VIOLATION file …/loop_.rs 1170 > 基準 1166`。
- **Step 2：** 起因是 2a608aca6（PR #605，SA-305）；該 commit 自己的 main run 51134308698 也因同一項失敗。76e62cc69 是出版紀錄，與失敗無關。
- **根因：** #605 增加 4 行，分支基準為 1174，所以 PR 的 lint 通過；#603（D-117）先合入並把 main 的基準下修為 1166，合併後才超標。不是任何一方的程式錯誤。
- **不 revert 的理由：** 沒有測試失敗，只差 4 行；revert 會撤掉整個 SA-305，並牽連等 #605 合入的 D-095、D-144、D-148。
- **做法：** 把權限規則判定的一段純搬移到 `loop_/rule_decision.rs`，並下修基準；不調高基準。

**追加（2026-12-23，lead 裁決）：main 的測試編譯失敗併入同一張 PR，不另開單。**
- main run 51144881388（6e494b44b）：`classifier/tests.rs:360` E0308。#609（f5af2e850）改了參數型別，#611 的測試沒有跟著改，屬合併後才出現的衝突。
- 推進器之後若為 6e494b44b、f5af2e850 產生新單，一律併到本單。
- `MAIN-CI-fail-2a608aca697d`、`MAIN-CI-fail-6f33dcb113b2` 已確認是同一個 `loop_.rs` lint 失敗，隨本單結案。
- 結案條件：PR 合入後，main 的 push run lint 與 build-test 都是 success。

**結案：**（triage 2026-12-23 04:03）PR #649 合入 main（31c96b9da）。`CI PASS 51153845626`：lint、build-test、scripts-e2e、fmt、deps、windows-build 皆 success。
