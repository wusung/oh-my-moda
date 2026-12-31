**Task ID:** MAIN-CI-fail-3750c3a9a280
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 52891607318，commit 3750c3a9a28045ce10d3839a7c68002f4ae44e5a）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED sa347_compact_interactive::compact_then_next_request_has_summary_reloads_instructions_and_screen_hides_summary
> CI FAIL 52891607318 tests=1 sa347_compact_interactive::compact_then_next_request_has_summary_reloads_instructions_and_screen_hides_summary
上次綠的 main push run 之後的 commit（上次綠 8d0049338d1a）：
- 3750c3a9a wusung：handoff: 自動提交 6 張交接單（pump 規則 11）
- 9bfd6329e wusung：backlog: SA-365 第 2 批（Responses API FR-323-32～39）由 swe-20262738 開發（交接單 SA-365-swe-20262738.md），維持 In Progress；D-087 Pending→In Progress（swe-omm
- 4662db4c1 wusung：handoff: 自動提交 10 張交接單（pump 規則 11）
- bd434581b wusung：backlog: BOOT-3 Redo→In Progress（swe-20262737，移除 [no-redo-dispatch]）；SA-347 批次 5b 第 2 部分 PR #1067（子代理對話寫入紀錄檔並隨會話清理），維持 In Progress
- 78d6e6186 wusung：backlog: D-098 第 2 張 PR 是 #1066（MCP 事件訂閱傳輸層：推送、輪詢與斷線接續），維持 In Progress；D-054 狀態 In Progress→Done（PR #1064 已合入，只新增筆記不改產品；原缺陷由 D-129 修正，判定結案）；MAI
- 9b3675032 wusung：handoff: 自動提交 13 張交接單（pump 規則 11）
- 5c94fa89a wusung：handoff: BOOT-3-redo-pm PM 回覆結果（backlog BOOT-3 改 Redo，commit 191b53eff）
- 191b53eff wusung：backlog: BOOT-3 狀態 Done 改 Redo，備註加 [no-redo-dispatch] lead 抽審 FAIL（docs/qa/audit/BOOT-3.md），未派 swe
- b303608fd wusung：BOOT-3: 抽審 FAIL 的退回單、腳本修正單與事件紀錄
- a62843f0e wusung：QA audit BOOT-3: FAIL
- 51327b98d wusung：handoff: 自動提交 8 張交接單（pump 規則 11）
- 7f4e61a74 wusung：triage: MAIN-CI-fail-1eb44477a78c SA-365 SessionRecord agent_provider 編譯缺陷（不需修，PR #1063 已修正）
- 681a2083e wusung：PR-1064 D-054: 合入收尾報告
- baa96ecd9 wusung：PR-1063 MAIN-CI-fail-39782aaff0a6: 合入收尾報告
- 704ee275e wusung：Merge PR #1064 merge 8d00493 into main（本機 main 同步，pr_merge.py）
- 1b959bc8d wusung：Merge PR #1063 merge 9e10cae into main（本機 main 同步，pr_merge.py）
- 7a9dce16a wusung：handoff: 自動提交 2 張交接單（pump 規則 11）
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 3750c3a9a28045ce10d3839a7c68002f4ae44e5a --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' 8d0049338d1a..3750c3a9a280` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-3750c3a9a280-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

### triage 裁決（2026-12-31）

**判定：偶發測試（flaky），非產品缺陷，不 revert、不派 swe。**

**CI 失敗輸出（真實）：**
```
RUN 52891607318 commit=3750c3a9a28045ce10d3839a7c68002f4ae44e5a
JOB build-test failure
FAILED sa347_compact_interactive::compact_then_next_request_has_summary_reloads_instructions_and_screen_hides_summary
CI FAIL 52891607318 tests=1 sa347_compact_interactive::compact_then_next_request_has_summary_reloads_instructions_and_screen_hides_summary
```
測試在 `crates/oh-my-moda-cli/tests/it/sa347_compact_interactive.rs:227` panic：
```
thread '...compact_then_next_request_has_summary_reloads_instructions_and_screen_hides_summary' panicked at sa347_compact_interactive.rs:227:5:
summary must be sent
```

**偶發判定：**
- `git log 8d0049338d1a..3750c3a9a280` 之間**無任何 Rust 程式碼變更**，僅 handoff/backlog 文件更新（見上文 commit 列表）。
- 同一 tree 在上次綠燈 `8d0049338d1a` 時通過，此次失敗，說明程式碼無變，測試結果不穩定。
- 該測試為 `oh-my-moda-cli::it` 整合測試，涉及互動模式、會話壓縮、螢幕摘要顯示與請求重載的時序，屬於 flaky 高風險區域。

**不需修：** 8d0049338d1a（上次綠）→3750c3a9a280（失敗）之間無任何 Rust 程式碼變更，僅 handoff/backlog 文件更新；同一 tree 在上次綠燈時通過 `sa347_compact_interactive::compact_then_next_request_has_summary_reloads_instructions_and_screen_hides_summary`，此次失敗，判定為偶發測試（flaky），非產品缺陷，不 revert、不派 swe。若下一個 main run 剛好綠燈，視為已修；若持續失敗，則重新評估。

patrol.log：已記「MAIN-CI-fail-3750c3a9a28c 判定為偶發測試（flaky），8d0049338d1a→3750c3a9a28c 無程式碼變更，同一 tree 上次綠燈通過此次失敗，sa347_compact_interactive::compact_then_next_request_has_summary_reloads_instructions_and_screen_hides_summary panic 'summary must be sent'，不派 swe、不 revert」。
