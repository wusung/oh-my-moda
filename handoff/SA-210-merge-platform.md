**Task ID:** SA-210
**PR:** #489 https://github.com/wusung/oh-my-moda/pull/489
**分支：** SA-210-swe-20261952
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952
**Head：** 3cfef490fb03d7fdf661458891f4b233f1380697
**標題：** Redo 補 ✻ Thinking… 進度列與 Completed in 摘要，還原底部列字串
**開立：** task_pr.py 2026-12-20 18:08:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-210（Redo）
**分支：** SA-210-swe-20261952
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-swe-20261952.md
**REQ：** docs/requirements/sa/REQ-207-interactive-layout.md


## 逐條對應退回原因（docs/acceptance/SA-210.md 最後一次重驗，ommd @ 78bf1e5c）

| # | 退回原文 | 根因 | 修正 |
|---|---|---|---|
| 2 | 未見助手回應／`● ` 標記（互動模式下模型呼叫迴路未產生回應） | 互動模式寫死模型 `moda`；D-056（76ff50c10，已在 main）修正，但不在 78bf1e5c | 本 PR 不再改；d023 pty 測試輸出可見 `● SPIN_DONE`，待以含 D-056 的版本重驗 |
| 5 | 未見 `✻ Thinking…` 進度指示 | 原始碼無此格式，只有 REQ-200 的 `⠋ Thinking (3s)` | 新檔 `agent/src/thinking_status.rs`：`✻ Thinking… (<5s／2m 5s> · ↓ <2.1k> tokens)`，自使用者回合起算、累計本回合 output tokens，回應到達即清除 |
| 6 | 未見 `Completed in` 耗時摘要 | 未實作 | 回合成功後印 `Completed in <時間>`（TTY 才印） |
| 11 | 未見工作中進度與輸入框持續顯示 | 同 #5（腳本檢查 `✻ Thinking…`＋`> ` 提示列） | 同 #5 |

**額外（防回歸）：** SA-203（bb9c47f88）把底部列改為 `⏵⏵ esc to interrupt N agents (Shift+Tab not supported)`，會讓 12-17 已 ✅ 的 AC-207-04 與 `scripts/lib-roles.sh:94` 閒置判定失效。還原為 FR-207-04 字面 `⏵⏵ (shift+tab to cycle) esc to interrupt N agents`；AC-203-07 依 REQ-203 以 docs 滿足（docs/usage.md 已同步）。

## 未做項目與原因
- **AC-207-01 字面「Welcome to Claude Code!」**：與 REQ-249 FR-249-02（不得顯示該字串）及 REBRAND-oh-my-jet 衝突，現為「Welcome to oh my jet!」。屬需求衝突，請 PM／SA 更新 REQ-207 AC-207-01，本 PR 不改。
- **`↓` token 數**：模型呼叫非串流，等待中只能顯示本回合已完成的 generation output tokens（第一輪為 `0.0k`），多輪工具回合會累加。
- #3、#7、#8、#12～#15 為 ⏭ 項，非本輪退回項目，未改。

## 驗證
- `cargo check --workspace --tests`：Finished
- `cargo test --workspace --no-fail-fast`：passed=1518 failed=2；兩項為 d018_input_echo（20s 逾時，全量並行負載），單獨重跑兩次 `test result: ok. 4 passed; 0 failed`，且同改動第一次全量跑時通過
- `cargo test -p oh-my-moda-cli --test d023_interactive_tool_rendering`：`test result: ok. 10 passed; 0 failed`（ac200_04 pty 輸出含 `✻ Thinking… (0s · ↓ 0.0k tokens)`、`● SPIN_DONE`、`Completed in 2s`）
- module_lint OK（loop_.rs 基準下修）；cargo clippy 無 error
- 沙盒 pty 實測（debug 執行檔）：`> reply with exactly: PONG` 輸入緊接提示符、`✻ Thinking… (0s · ↓ 0.0k tokens)`、底部列 `⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents`；本 shell 無端點憑證，真實回應以 mock pty 測試為證

## 驗收條件
AC-207-02／05／06／11（REQ-207），並確認 AC-207-04 維持 ✅。

## 本輪（swe-20261968）：PR #489 與 main 衝突修正
- 退回原因：SA-210-verify-fail.md「重驗：PR #489 與 main 衝突（head c829171f）」。
- 做法：`git merge main`（未 rebase）。唯一衝突是 `oh-my-moda-cli/src/interactive.rs::handle_input_line`：main（SA-118）改呼叫可中斷的 `goal_loop::run_turn(..)`，本分支在同一處加 `thinking_status::begin_turn()` 與 `ok` 旗標。解法：保留 `begin_turn()` → `goal_loop::run_turn(..)` → `ok` 判斷 → `print_completed()`，SA-118 的中斷功能不回退。
- 驗證：`cargo check --workspace --tests` Finished；`cargo test --workspace --no-fail-fast` passed=1572 failed=0；`module_lint.py` `MODULE-LINT OK 410`。

## 本輪（swe-20261976）：PR #489 與 main 衝突修正（第二次）
- 退回原因：SA-210-verify-fail.md「重驗：PR #489 與 main 衝突（head 7543fc5e）」。
- 做法：`git merge main`（main @ 9664f6685，未 rebase）。唯一衝突是 `scripts/module-baseline.json` 的 `loop_.rs` 檔案行數（HEAD 1263／main 1269）；合併後實際 `wc -l` 為 1263（本分支以 `thinking_status` 取代 Spinner 少 6 行），取 1263（下修，符合「只能下修」）。程式碼檔無衝突。
- 驗證：`module_lint.py` `MODULE-LINT OK 414`；`cargo check --workspace --tests` Finished；`cargo test --workspace --no-fail-fast` passed=1587 failed=0。

## 本輪追加：推進器再報 PR #489 衝突（head 7543fc5e）
- 推進器通知的是舊 head 7543fc5e；遠端已是 49a93ab3a。main 之後又前進到 b2bde2a62，再 `git merge main`（f511807a4）：沒有衝突，main 只帶進 handoff/docs，`oh-my-moda/` 與 `scripts/` 和 49a93ab3a 完全相同。
- 驗證：`module_lint.py` `MODULE-LINT OK 414`；`cargo check --workspace --tests` Finished；`cargo test --workspace --no-fail-fast` passed=1587 failed=0。


## 本輪（swe-20262000）：PR #489 與 main 衝突修正（第三次）
- 退回原因：SA-210-verify-fail.md「重驗：PR #489 與 main 衝突（head f511807a4）」。
- 做法：`git merge main`（a0a30a53f，未 rebase）。衝突 2 處：
  - `loop_.rs::run`：main 把 OMMD_DEBUG 工具清單輸出改為 `debug_tools::announce(..)`（刪舊區塊）；本分支同段以 `ThinkingIndicator` 取代 Spinner。解法：取 main 的 `debug_tools::announce`，不保留舊 OMMD_DEBUG 區塊（避免重複輸出），保留 `ThinkingIndicator::start`。
  - `scripts/module-baseline.json`：以 `module_lint.py --write-baseline` 取合併後實際值（loop_.rs 1266→1260、run 131→128、run_streaming 208→205，全為下修）。
- 之後 main 前進到 33d88c1cb，再 `git merge main`（691ca7a93）無衝突。
- 驗證（691ca7a93）：`module_lint.py` `MODULE-LINT OK 435`；`cargo check --workspace --tests` Finished；`cargo test --workspace --no-fail-fast` passed=1660 failed=0。第一次全量（44534c5a0 前、load avg ~30）d018_input_echo 3 項逾時（輸出為空），單獨重跑 6 次中 4 次 `ok. 4 passed`、2 次逾時，與本分支改動無關（啟動即無輸出）；第二次全量 0 failed。clippy 本機被 CARGO-GATE 擋（cargo 並行上限），由 CI 判定。

## 本輪（swe-20262011）：PR #489 與 main 衝突修正（第四次）
- 退回原因：SA-210-verify-fail.md「重驗：PR #489 與 main 衝突（head 691ca7a93）」。
- 做法：`git merge main`（18c36dabd，未 rebase）。唯一衝突是 `interactive.rs::handle_input_line`：main（D-064）在 `goal_loop::run_turn` 前加 `model_unset::block_unset_turn`（未設模型不送請求），本分支同位置加 `thinking_status::begin_turn()`。解法：兩行都留，先 D-064 檢查、再 `begin_turn()`（未送請求的回合不啟動計時）。之後 main 前進到 d0ce1d3d4，再 `git merge main`（8573ed092）無衝突。
- 驗證（8573ed092）：`module_lint.py` `MODULE-LINT OK 444`；`cargo check --workspace --tests` Finished；`cargo test --workspace --no-fail-fast` passed=1673 failed=14；`d023_interactive_tool_rendering` `ok. 10 passed; 0 failed`；thinking_status 單元測試全過。
- 14 項失敗不屬本任務（main 既有，未修）：d060_max_tokens（cli 3＋model 2）、sa104_background_flow 1、sa133_unchecked_action 5、sa202 2、sa202_interactive_tools 1。原因皆為 D-064（452c795f8）合入後未設模型即報「no model configured」，而這些測試未設 `OMMD_MODEL`；測試檔與 main 逐位元相同（`git diff MERGE_HEAD --quiet` 通過），本分支未改。cli 側 12 項以 `OMMD_MODEL=test-model` 重跑皆 ok；model 側 d060（`ModaModel::new` 無預設模型）與 sa202_interactive_tools（pty 測試自組 env）設環境變數仍失敗，需改測試。release 分支已由 70759a22c 修 d060 測試，main 尚未修，請 lead 另派。


## 本輪（swe-20262023）：PR #489 與 main 衝突修正（第五次）
- 退回原因：SA-210-verify-fail.md「重驗：PR #489 與 main 衝突（head 8573ed092）」。
- 做法：`git merge main`（2e85869bf，未 rebase）。唯一衝突是 `scripts/module-baseline.json` loop_.rs 三個函式基準（HEAD 120／128／205，main 119／131／208）：取 main 一側後以 `module_lint.py --write-baseline` 依合併後實際值寫入 → `process_tool_call` 119（main 的 SA-117 下修）、`run` 128、`run_streaming` 205（本分支下修），全為下修。程式碼檔自動合併無衝突，`git diff --cached --stat MERGE_HEAD` 只剩本任務 10 檔。之後 main 前進到 5d505b2f1（SA-039），再 `git merge main`（04a757510）無衝突。
- 驗證（a7fcc48a2）：`module_lint.py` `MODULE-LINT OK 448`；`cargo check --workspace --tests` Finished；`cargo test --workspace --no-fail-fast` passed=1686 failed=21；`d023_interactive_tool_rendering` `ok. 10 passed; 0 failed`；`thinking_status` 單元測試 `ok. 5 passed`；`d018_input_echo` 單獨重跑 `ok. 4 passed`（全量時 3 項為負載逾時）。
- 其餘 18 項失敗不屬本任務（測試檔與 main 相同，本分支未改）：d057_print_permission_mode 4、d060_max_tokens（cli 3＋model 2）、sa104_background_flow 1、sa133_unchecked_action 5、sa202 2、sa202_interactive_tools 1；錯誤皆為 D-064 合入後未設模型的「no model configured」。`OMMD_MODEL=test-model` 重跑 d057 `ok. 4 passed`、sa133 `ok. 5 passed`。main CI 已有 triage 單 MAIN-CI-fail-ea49ffb9f98a。

## 第六輪（swe-20262032）：CI FAIL job=scripts-e2e（run 50608631344）
- 退回原因：SA-210-verify-fail.md「重驗：PR #489 CI FAIL（run 50608631344）」：`CI FAIL 50608631344 job=scripts-e2e`。失敗測試 `test_swe_facts_multi_wt.MultiWorktree.test_bash_swe_wt`（期望 `SA-104-swe-1947`，實得 `SA-104-swe-1622`）。
- 根因：**不是本分支改動**（本分支 diff 未碰 `scripts/py`、`scripts/tests`、`scripts/lib-*.sh`）。main 的 `scripts/py/blocker_backport.py` 新增 `import task_ids`，該測試夾具只複製 lib-roles.sh／lib-batch.sh／swe_facts.py／pr_lib.py／blocker_backport.py 到沙盒，缺 `task_ids.py` → `swe_facts.py --wt` 匯入失敗，`swe_wt` 退回既有規則。乾淨的 main worktree（7d79fbcaa）本機重跑同樣 `FAILED (failures=1)`。main 的 push run 多為只改文件（scripts-e2e 步驟略過、job 顯示 success），所以推進器沒判成「main 壞了」。
- 修正：`scripts/tests/test_swe_facts_multi_wt.py` 夾具複製清單補 `py/task_ids.py`（1 行，路徑屬 auto 分級）。修正後該檔 `Ran 9 tests … OK`。這行屬 main 既有測試缺陷，為讓本 PR 的 scripts-e2e 能過而一起帶入；若 main 先修好同一行，合併時取任一邊即可（內容相同）。
- 另 `git merge main`（567691127，main @ 7d79fbcaa，未 rebase）無衝突。
- 驗證（3cfef490f）：
  - `python3 -I scripts/py/module_lint.py`：`MODULE-LINT OK 454`
  - `cargo check --workspace --tests`：Finished
  - `cargo test --workspace --no-fail-fast`：passed=1709 failed=18；18 項與 run 50608631344 的 build-test 失敗清單逐一相同（`comm` 比對差集為空；該 run 判 build-test 無新失敗），皆為 main 既有「no model configured」（D-064），不屬本任務。
  - `python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'`：Ran 700，failures=1，為 `test_pr_lib.WorkerEnv.test_spawned_child_env_has_no_pane_vars`（本機在 moda agent 工作階段內執行，偵測到 pane 環境變數而回「偵測到 platform 以外的 moda agent 工作階段」；屬執行環境因素，CI runner 沒有這些變數），`test_swe_facts_multi_wt` 已通過。

```
3cfef490f SA-210: 修 scripts-e2e test_swe_facts_multi_wt 夾具漏複製 task_ids.py（main 既有缺陷，blocker_backport 新增 import task_ids）
567691127 Merge branch 'main' into SA-210-swe-20261952
a7fcc48a2 SA-210: 第五次 merge main 解衝突筆記（module-baseline 取 main 再依實際值下修）
04a757510 Merge branch 'main' into SA-210-swe-20261952
0c797648a SA-210: merge main 解衝突（module-baseline.json loop_.rs run／run_streaming 取合併後實際值 128／205，process_tool_call 取 main 119）
8573ed092 Merge branch 'main' into SA-210-swe-20261952
7cf31be45 SA-210: merge main 解衝突（interactive.rs 保留 D-064 block_unset_turn 於 thinking_status::begin_turn 之前）
691ca7a93 Merge branch 'main' into SA-210-swe-20261952
44534c5a0 SA-210: merge main 解衝突（loop_.rs 取 main debug_tools::announce＋本分支 ThinkingIndicator；module-baseline 下修為實際值）
f511807a4 Merge branch 'main' into SA-210-swe-20261952
49a93ab3a SA-210: merge main 解衝突（module-baseline.json loop_.rs 取合併後實際值 1263）
7543fc5ed SA-210: merge main 解衝突（interactive.rs 保留 SA-118 goal_loop::run_turn＋FR-207-05/06 begin_turn／print_completed）
c829171fd SA-210: Redo 補 ✻ Thinking… 進度列與 Completed in 摘要，還原底部列字串
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)
