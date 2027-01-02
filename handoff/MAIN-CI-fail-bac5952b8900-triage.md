**Task ID:** MAIN-CI-fail-bac5952b8900
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 53241450977，commit bac5952b89003e445e9b312fc19123d5467821a3）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED sa376_mtls::endpoint_refuses_without_a_client_certificate
> CI FAIL 53241450977 tests=1 sa376_mtls::endpoint_refuses_without_a_client_certificate
上次綠的 main push run 之後的 commit（上次綠 06f0911fccb6）：
- bac5952b89 wusung：handoff: 自動提交 5 張交接單（pump 規則 11）
- 9d869456d1 wusung：PM: PR #1231 新 head 裁決修正（SA-150 實作缺陷，補 verify-fail）
- 7d1d6d0599 wusung：handoff: 自動提交 6 張交接單（pump 規則 11）
- f23afc11f1 wusung：handoff: 自動提交 5 張交接單（pump 規則 11）
- 16d3c15e39 wusung：handoff: 自動提交 4 張交接單（pump 規則 11）
- 6dcfd11987 wusung：PR-1108 SA-116: 回覆收尾完成
- 0897fd7f7b wusung：PR-1108 SA-116: 合入收尾報告
- 8e4adac25c wusung：QA audit D-070: PASS
- aa5feeb30c wusung：Merge PR #1108 merge 69c5a3b into main（本機 main 同步，pr_merge.py）
- 69c5a3b276 Wusung Peng：Merge pull request #1108 from wusung/SA-116-swe-20262790
- d7de99e8fc wusung：handoff: 自動提交 1 張交接單（pump 規則 11）
- 646c03e6b7 wusung：deploy: ommd @ 1edc846fdd (BOOT-3 BOOT-4 CC-ALLTOOLS D-004 D-008 D-009 D-015 D-016 D-018 D-019 D-020 D-021 D-022 D-023 D-025 D-025-swe-ommd-ha
- 290715f403 wusung：handoff: 自動提交 1 張交接單（pump 規則 11）
- 6ae01e3351 wusung：Merge branch 'main' into SA-116-swe-20262790
- fb5fb95eb9 wusung：Merge branch 'main' into SA-116-swe-20262790
- 531097034f wusung：SA-116: 啟動時就記下會話 ID，第一個 /goal 回合中的 /status 顯示 Session ID
- 6deb40e601 wusung：Merge branch 'main' into SA-116-swe-20262790
- 5684776a48 wusung：Merge branch 'main' into SA-116-swe-20262790
- 504c2b9dcf wusung：SA-116: /status 的 Version 與 --version 一致，未設定模型顯示 not set
- f1fe1ead7d wusung：Merge branch 'main' into SA-116-swe-20262790
- 4009c888f0 wusung：SA-116: 依 lead 審查修正閒置時的會話名稱與三項測試
- 79a0b39723 wusung：SA-116: instant 模組改為獨立檔案，input_queue.rs 放回原位置
- c8626430d2 wusung：SA-116: 回應進行中立即執行 /status
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha bac5952b89003e445e9b312fc19123d5467821a3 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' 06f0911fccb6..bac5952b8900` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-bac5952b8900-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

**裁決：** 修正，不為偶發失敗。

**根因：** p6 (06f0911fccb6) → bac5952b8900 之間 SA-116 合入 PR #1108（commit 69c5a3b276，Merge pull request #1108 from wusung/SA-116-swe-20262790）改動了 `-p` 模式核心檔案（input_queue.rs、goal_command.rs、goal_loop.rs、session_switch.rs、status_view.rs）。失敗測試 `sa376_mtls::endpoint_refuses_without_a_client_certificate` 執行 `sandbox.run(&["-p", "go"])`，與 `-p` 模式行為相關，判定為 SA-116 引入的回歸。

**派出：** 寫 verify-fail 檔 `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-bac5952b8900-verify-fail.md`（分類：實作缺陷），推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe 在原分支 `SA-116-swe-20262790` 修正；或交肇事角色 SA-116 在原處修正。

**預計驗證方式：** GitHub CI build-test job 綠燈，`sa376_mtls::endpoint_refuses_without_a_client_certificate` 通過；run 53241450977 的失敗不再重現。
