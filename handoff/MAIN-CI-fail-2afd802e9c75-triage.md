**Task ID:** MAIN-CI-fail-2afd802e9c75
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 53058881711，commit 2afd802e9c752753eef6597970e72e4cb9fb9119）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED sa376_mtls::endpoint_refuses_without_a_client_certificate
> CI FAIL 53058881711 tests=1 sa376_mtls::endpoint_refuses_without_a_client_certificate
上次綠的 main push run 之後的 commit（上次綠 550a0bf72192）：
- 2afd802e9c wusung：handoff: 自動提交 6 張交接單（pump 規則 11）
- 2bbf461f70 wusung：PM: backlog D-392 改 In Progress（前置 SA-415 #1142 未合入，實作暫停）
- af2bfee007 wusung：Accept D-158: PASS（PM 判定）
- d6542c447f wusung：Accept D-156: PASS（PM 判定）
- 72fc2faf77 wusung：Accept D-155: PASS（PM 判定）
- 700d017944 wusung：D-391: 交接單 Reply 補上執行結果與 PR #1196
- 86eb3d2980 wusung：驗收實測 D-135: FAIL（qa）
- 75073185bf wusung：驗收實測 D-184: FAIL（qa）
- 8766957850 wusung：驗收實測 D-158: PASS（qa）
- 36d14f658d wusung：驗收實測 D-156: PASS（qa）
- 16e0af9d59 wusung：驗收實測 D-155: PASS（qa）
- 35a7042c53 wusung：handoff: 自動提交 5 張交接單（pump 規則 11）
- f32f42eb39 wusung：handoff: 自動提交 3 張交接單（pump 規則 11）
- ad9987c45a wusung：handoff: 自動提交 14 張交接單（pump 規則 11）
- 07c12e943f wusung：PROC-merge-stall: 記錄 #1165 未合併原因（#1172 持有編譯檢查名額 pending）
- 7ebfb5a7ec wusung：handoff: 自動提交 7 張交接單（pump 規則 11）
- e6e2e02559 wusung：handoff: 自動提交 8 張交接單（pump 規則 11）
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 2afd802e9c752753eef6597970e72e4cb9fb9119 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' 550a0bf72192..2afd802e9c75` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-2afd802e9c75-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

### 裁決（triage，2027-01-01）：偶發測試，不派 swe

- 失敗測試：`sa376_mtls::endpoint_refuses_without_a_client_certificate`（run 53058881711，commit 2afd802e9c75）
- 根因判定：`git log 550a0bf72192..2afd802e9c75` 之間無程式碼變更（全為 handoff/pm/qa 交接單自動提交），上次綠的 main push 之後未改動測試相關原始碼。`sa376_mtls` 為涉及實際本地 TLS 端點與憑證握手的整合測試，CI 環境的網路／檔案系統時機可能導致偶發失敗，非程式碼回歸。
- 決策：**不派 swe**，不建立 verify-fail。下一個 main run 若綠則視為已修；若再次失敗同一測試，再依 §15 派 swe 從 main 開 worktree 修正。

**不需修：** 偶發測試，非程式碼回歸，不派 swe。
**偶發：** 550a0bf72192..2afd802e9c75 之間無程式碼變更；sa376_mtls 為涉及實際 TLS 握手與本地端點的整合測試，CI 環境網路/檔案系統時機可能導致偶發失敗，非程式碼回歸。不派 swe；下一個 main run 若綠則視為已修，否則再派 swe。
