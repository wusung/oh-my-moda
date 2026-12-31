**Task ID:** MAIN-CI-fail-f949a93c2e90
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 52564841560，commit f949a93c2e902b5d6c5abd1bde0440bbeba1f09e）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED d207_mcp_server_type::n4_approval_shows_what_will_run
> CI FAIL 52564841560 tests=1 d207_mcp_server_type::n4_approval_shows_what_will_run
上次綠的 main push run 之後的 commit（上次綠 ac72a61cebbe）：
- f949a93c2 wusung：handoff: 自動提交 15 張交接單（pump 規則 11）
- d14dcbc92 Wusung Peng：Merge pull request #988 from wusung/D-318-swe-20262631
- df587a9f5 Wusung Peng：Merge pull request #986 from wusung/D-186-swe-20262627
- c49355cf1 Wusung Peng：Merge pull request #985 from wusung/D-271-swe-20262630
- a256c957c wusung：handoff: 自動提交 6 張交接單（pump 規則 11）
- 64d157cca wusung：pm: D-273 已派 swe-20262634，狀態改為 In Progress
- 6a98e2d8e wusung：handoff: 自動提交 5 張交接單（pump 規則 11）
- eeef401b5 wusung：deploy: ommd @ 363bd9843 (BOOT-4 CC-ALLTOOLS D-004 D-008 D-009 D-015 D-016 D-018 D-019 D-020 D-021 D-022 D-023 D-025 D-025-swe-ommd-handoff-exe
- 8761b3402 wusung：驗收回歸 e3420b7ef: FAIL 89
- c16205355 wusung：pm: D-273/D-229 已派；D-318 PR #988；D-166/D-169 PR #984 已合入；D-307 轉 sa 確認 MCP 握手
- 38057bc40 wusung：PR-984 D-166: 合入收尾報告
- 5ad37d09a wusung：handoff: 自動提交 4 張交接單（pump 規則 11）
- 4d770474b wusung：D-318: /skill load 與 /skill remove 保留到會話
- cc6e35421 wusung：D-186: 斜線命令測試補上技能路徑設定
- dc31ba6d3 wusung：D-271: grep 的 --include= 等選項接受未加引號的萬用字元
- 818795c61 wusung：D-186: 還原過期交接單 D-186-swe-ommd.md（不納入本單改動）
- 7fe095d02 wusung：D-186: 過濾外部文字的終端控制字元
- d667eb7e2 wusung：D-186: 端點錯誤、session logs 與 critique 輸出過濾終端控制字元（試跑，部分範圍）
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha f949a93c2e902b5d6c5abd1bde0440bbeba1f09e --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' ac72a61cebbe..f949a93c2e90` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-f949a93c2e90-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

### 裁決（2026-12-30，triage；lead 裁決 2026-12-30）

**判定：** 不穩定測試（時間競態），非產品缺陷，不需修正，不另派 swe。

**根因：** `d207_mcp_server_type::n4_approval_shows_what_will_run` 失敗是互動模式在背景啟動 MCP 伺服器，測試看到提示字元「選擇 [y/a/N]:」就檢查伺服器是否已啟動，偶爾時機太早而讀到不完整的伺服器類型顯示（`'srv'（stdio/http）`）。PR #981（SA-336，head 775b8fd，未含 D-318/D-186）同一 CI run（52564860662）也出現相同失敗，證明並非近期 main 合入造成。lead 已裁決：產品程式不改，僅測試時序問題（見 `handoff/SA-336-verify-fail.md`「lead 裁決：CI 的 d207 失敗是測試的時間競態，產品程式不改（2026-12-30）」）。

**證據：**
- `ci-result.sh`：build-test job 單一失敗 `d207_mcp_server_type::n4_approval_shows_what_will_run` run=52564841560。
- PR #981 CI run 52564860662 相同失敗 `d207_mcp_server_type::n4_approval_shows_what_will_run`，PR #981 分支未含近期 main 合入（D-318/D-186），故非近期 commit 回歸。
- lead 裁決：互動模式背景啟動 MCP 伺服器，測試看到提示字元就檢查，偶爾太早；產品程式不改。

**行動：** 不 revert、不另派 swe、不改產品碼。**偶發：** 測試為背景 MCP 伺服器啟動與 TUI 顯示的時序競態，重跑可能通過。若下一個 main run 綠，視為已修復，不派 swe（patrol.log 記一行「不派 swe：main 不是紅的…」）。

**patrol.log：** 已記「MAIN-CI-fail-f949a93c2e90 改判為不穩定測試（時間競態），非產品缺陷，不 revert、不另派 swe」。

**不需修：** lead 已裁決產品程式不改，僅測試時序競態；修正僅在 PR #981（SA-336）分支由 lead 透過 `/tmp/lead-336/d207/finish.sh` 處理，與 main 無關。

**不開 PR、不自行 revert、不自行改程式碼（triage §8.3 越權）。**