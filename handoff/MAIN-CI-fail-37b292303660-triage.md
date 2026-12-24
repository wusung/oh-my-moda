**Task ID:** MAIN-CI-fail-37b292303660
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 51464602194，commit 37b2923036608c1e0b075cd223566eae1c181c93）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED sa341_http_hook::failures_continue_by_default_and_block_on_request
> CI FAIL 51464602194 tests=1 sa341_http_hook::failures_continue_by_default_and_block_on_request
上次綠的 main push run 之後的 commit（上次綠 8393bdf148e2）：
- 37b292303 Wusung Peng：Merge pull request #688 from wusung/pr/release-notes-after-create
- 243cab248 wusung：sa: REQ-189 OQ-9 標為已裁決（維持 D-028；D-250 分兩批，lead 代為提交）
- 816202cbd wusung：handoff: 自動提交 6 張交接單（pump 規則 11）
- 9ce0d7799 wusung：pm: D-252 更正偶發的證據
- 0d397f1dd wusung：lead: D-242 更新拆檔後的路徑；SA-315 裁決 structuredContent 的計算方式
- d3b0806a1 wusung：triage: MAIN-CI d876679b6673 為偶發，歸 D-252，不 revert
- d2d28fad8 wusung：lead: D-252＋D-211 交接單
- 419db12bb wusung：PR-753 REFAC-003: 合入收尾報告
- 3885726c6 wusung：pm: REFAC-003 已合入 main（PR #753），D-242 可派
- 2eff62c81 wusung：coordinator: PR #711 review 修正重推（settings override）
- 527f59b12 wusung：Merge PR #753 merge eba9116 into main（本機 main 同步，pr_merge.py）
- eba9116a6 Wusung Peng：Merge pull request #753 from wusung/REFAC-003-swe-20262363
- aff9fad15 wusung：rel-pm: v0.11.0 規劃核對（07:18），納入 D-236，條件不變
- 7cc59c183 wusung：pm: D-236 已合入 main（PR #751），D-252 可派
- 041de8a0f wusung：PR-751 D-236: 合入收尾報告
- 002a0717d wusung：lead: 等前置 PR 的 swe 占住名額，請 coordinator 改流程工具
- 8fc1ebf28 wusung：Merge PR #751 merge 0669eda into main（本機 main 同步，pr_merge.py）
- 2ed3765bb wusung：lead: D-226、D-227 修正輪 2 由 swe-20262369 接手；D-242 改寫基底條件
- 0669eda24 Wusung Peng：Merge pull request #751 from wusung/D-236-swe-20262360
- e3d352388 Wusung Peng：Merge pull request #670 from wusung/pr/regress-order
- bc2b70cea wusung：coordinator: 收件 PR #711 review FAIL（settings override 檔）
- eaaafe740 wusung：handoff: 自動提交 34 張交接單（pump 規則 11）
- cd49a8866 wusung：coordinator: PR #708 第 3 輪修正重推
- 575d6b8fb wusung：pm: SA-303 追加驗收：回合結束到提示框之間的回顯
- 75d31791d wusung：D-236: 即時位置測試依實際畫面決定終端高度與填充列數
- 4a00612ef wusung：pm: 登錄 D-252（回合中縮放後底部區沒有完整恢復）
- 11e6379ea wusung：lead: D-251 派 swe-20262368
- 02b6abe5e wusung：Merge branch 'main' into REFAC-003-swe-20262363
- ceec3f7f6 wusung：REFAC-003: 拆分 settings.rs 到 settings/ 下的 11 個檔（純搬移）
- 1daee05c6 wusung：Merge branch 'main' into D-236-swe-20262360
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 37b2923036608c1e0b075cd223566eae1c181c93 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' 8393bdf148e2..37b292303660` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-37b292303660-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

**triage（2026-12-24）：** 修正測試，不 revert。派修單：`/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-37b292303660-verify-fail.md`（推進器規則 10 開 swe）。

步驟 1 輸出（節錄；我用 `--baseline 37b292303660^1`，未加 `--require`，scripts-e2e 與 lint 都是 success）：
```
RUN 51464602194 commit=37b2923036608c1e0b075cd223566eae1c181c93
JOB build-test failure
JOB lint success
JOB scripts-e2e success
FAILED sa341_http_hook::failures_continue_by_default_and_block_on_request
BASE 51459526912 failed=0
CI NEWFAIL 1 sa341_http_hook::failures_continue_by_default_and_block_on_request run=51464602194 base=51459526912
```
`3910 tests run: 3909 passed, 1 failed, 9 skipped`。

**肇事來源：** 不是清單內的 commit。PR #688 只改 `release.yml` 與 `release.md`。失敗的測試來自 9ec339f2d（SA-341，2026-12-23 12:35），從那時起就有這個競態。

**根因（讀碼加 CI 紀錄推得，未在本機重現）：** 測試先綁定再釋放一個埠，當成「連線被拒」的埠；並行案例的模型 stub 之後拿到同一個埠。紀錄中「連線被拒」案例的 hook 連線成功而放行，同時「HTTP 307」案例的模型 stub 少了第 1 則回覆，直接回 `reply-2`，兩者吻合。產品行為正確。

**驗證方式：** 修正後該測試檔連續 20 次通過，PR 的 CI build-test 實際執行 `cargo test` 且為 success。

### 派工更正（triage，2026-12-24 10:0x）
- **推進器不會派這張單。** d6225ba6f 的 main run 51480992766 實際跑過 `cargo test` 並通過，`main_broken.py` 因此判定已修；但測試碼沒有改過（最後改動仍是 9ec339f2d），之後還會偶發。
- **改由 triage 派工，登錄為 D-253（High）。** swe 名額 4/4 已滿，排隊；main 目前是綠的，不使用 MAIN-CI 單可超額 1 個的例外。swe 低於上限時，由 triage 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-fix-start.sh MAIN-CI-fail-37b292303660`。
- **排隊順序（lead 裁決，2026-12-24）：** D-194 修正輪（swe-20262375）→ D-253 → D-249。swe-20262375 開始工作後，下一個空位由 triage 直接派 D-253。
- **已派出（2026-12-24 10:4x，lead 同意使用 3/4 的空位）：** swe-20262377（wD:p33N），交接單 `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-37b292303660-swe-20262377.md`。
- 推進器的缺口另單：`/home/ubuntu/Workspace/oh-my-moda/handoff/PUMP-flaky-mainci-dispatch-coordinator.md`。

### 結案（triage，2026-12-24）
- PR #762 已合入 main（7cb56a617），PM 已將 D-253 標 Done。PR head cee2d3d87 的 CI run 51501237832 為 success，`cargo test` 步驟實際執行並通過。
- 合入 commit 自己的 main run 51502640759 被取消，沒有結果；後續 main run 51502753497 在寫本段時仍在執行。
- 其餘同樣寫法由 D-260（Pending、Low，lead 排程）處理，共 6 處，已含 lead 列的 4 處。目前不派。
- 基底含 7cb56a617 的 CI 若再出現同一測試失敗，視為新缺陷，不得當已知偶發重跑。
