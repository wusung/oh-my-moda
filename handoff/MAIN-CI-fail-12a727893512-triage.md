**Task ID:** MAIN-CI-fail-12a727893512
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 51998517693，commit 12a727893512d6abf91cb91f4a045213a3fabc7c）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED d235_worktree_state::l11_parallel_sessions_do_not_interfere
> CI FAIL 51998517693 tests=1 d235_worktree_state::l11_parallel_sessions_do_not_interfere
上次綠的 main push run 之後的 commit（上次綠 14de914c0903）：
- 12a727893 wusung：handoff: 自動提交 4 張交接單（pump 規則 11）
- 40f2629f4 wusung：PR-872 SA-255: 合入收尾報告
- d724250a1 wusung：handoff: 自動提交 2 張交接單（pump 規則 11）
- 28cc0d609 wusung：PR-871 D-301: 合入收尾報告
- b18fdb93f wusung：handoff: 自動提交 7 張交接單（pump 規則 11）
- f455d833f wusung：deploy: ommd @ a5c1230a5 (BOOT-4 CC-ALLTOOLS D-004 D-008 D-009 D-015 D-016 D-018 D-019 D-020 D-021 D-022 D-023 D-025 D-025-swe-ommd-handoff-exe
- ca9244247 Wusung Peng：Merge pull request #872 from wusung/SA-255-swe-20262496
- 0cdc7473a Wusung Peng：Merge pull request #871 from wusung/D-301-swe-20262498
- 07d88d42d wusung：handoff: 自動提交 3 張交接單（pump 規則 11）
- 0ecdada10 wusung：D-301: 背景會話登記工作目錄時重試建目錄，避免與父行程刪空目錄競爭
- 759d53195 wusung：SA-255: Redo 修正多條啟動警告合併為單行的缺陷
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 12a727893512d6abf91cb91f4a045213a3fabc7c --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' 14de914c0903..12a727893512` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-12a727893512-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

**需根因調查（不以偶發結案）：** D-301（`0ecdada10`，`create_dir_all` 重試，避免背景會話與父行程刪空目錄競爭）已合入 main 且在失敗 commit 12a727893512 的 ancestry 中（`14de914c0903..12a727893512` 範圍內，第 18 列），但 `d235_worktree_state::l11_parallel_sessions_do_not_interfere` 仍在 run 51998517693 失敗。此為新測試（非 the_supervisor_registers_its_working_directory），但 D-301 觸及同一區塊（`crates/oh-my-moda-cli/src/active_registry.rs` 並行 `register_in`／`remove_created_dirs`），且測試兩平行會話共用同一 Repos 與登記目錄。D-301 重試可能不足以涵蓋所有競態路徑，非偶發，需修正。寫 `handoff/MAIN-CI-fail-12a727893512-verify-fail.md`。派出的 swe 交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-12a727893512-swe-20262502.md（swe-20262502），推進器規則 10 以 `swe-fix-start.sh` 從 origin/main 開 swe（或 `main_broken.py fix-dispatch` 自動開）。