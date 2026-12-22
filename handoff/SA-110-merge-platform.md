**Task ID:** SA-110
**PR:** #528 https://github.com/wusung/oh-my-moda/pull/528
**分支：** SA-110-swe-20262048
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-110-swe-20262048
**Head：** d842360f7d2aac5b210adf9e46b2d9474dbf6eba
**標題：** Redo goal 寫入 session transcript 並於 resume 還原、goal 迴圈中輸入不遺失
**開立：** task_pr.py 2026-12-20 20:15:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-110（Redo：驗收 FAIL，PM 判定 2026-12-20 09:55，分類＝實作缺陷）
**分支：** SA-110-swe-20262048
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-110-swe-20262048
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-110-swe-20262048.md
**REQ：** docs/requirements/sa/REQ-091-goal.md；驗收檔 docs/acceptance/SA-110.md

## Commits（main..HEAD）
```
d842360f7 Merge branch 'main' into SA-110-swe-20262048
255a59f7c SA-110: Redo goal 寫入 session transcript 並於 resume 還原、goal 迴圈中輸入不遺失
```

## 逐條對應退回原因（PM Redo 範圍 1～4）
1. **goal 寫入 session、`--resume`／`--continue` 還原為 active、計時歸零（AC-091-06 ❌）**
   - 新檔 `crates/oh-my-moda-agent/src/goal/transcript.rs`：每次 goal 狀態變動，把 `{"type":"goal","event":…,"condition":…,"reason":…,"timestamp":…,"state":<完整 GoalState 或 null>}` 附加到 `<id>.messages.jsonl`（`HistoryRecorder::record_raw`，只寫檔、不進對話緩衝）。state 內容有條件、回合數、token、最近理由、達成紀錄。
   - `session_helpers::attach_history`（`--resume`、`--continue`、互動 `/resume` 都走這裡）用 `transcript::restore` 讀最後一筆 goal 事件。active 的 goal 還原後 `started_at=now`（計時歸零），卡死、重試、背景等待等計數也一併重設；已達成或失敗的紀錄原樣保留，`/goal` 可以顯示達成紀錄（FR-091-05）；最後一筆是清除時不還原。
2. **goal 事件寫入 transcript 檔（PM 裁決 transcript＝檔案）**：事件有 set（`/goal <cond>`）、not_yet_met／achieved／failed（評估成功後，`goal_loop::record_evaluation`）、cleared（`/goal clear`、`/clear`、不可恢復錯誤，後者附錯誤訊息）。`read_history` 遇到未知 `type` 會略過，所以既有的對話注入、recap、usage、insights 不受影響（單元測試驗證）。
3. **goal 迴圈執行中的使用者輸入排隊、不遺失**
   - 根因（以 pty＋stub 重現）：最後一個回合中，Esc 監看器把第二行的字元 `/goal` 讀進 `stdin_gate` pending，Enter 則在評估期間才進 fd。`read_stdin_units` 取出 pending 的第一行後馬上 drain fd，把晚到的 `\n` 接到第一行後面，`/goal` 因此卡在 pending，之後跟下一行黏成 `Unknown command: /goal/exit`。
   - 修正：新增 `line_input::may_drain_stdin`，pending 還有位元組時不 drain fd（新增 `stdin_gate::has_pending`），pending 逐行依序處理完才讀 fd。修正後同一個 pty 時序顯示 `Goal cleared` → `No goal set.`，另外 burst、split、評估期間輸入三種時序也都正確。
4. **測試**
   - `goal::transcript::tests`（3 個）：resume 還原 active 並計時歸零、goal 行不進對話歷史、achieved／cleared 事件、事件對應。
   - `line_input::tests::pending_partial_line_is_not_overtaken_by_later_stdin`：pending `"/goal stop\n/goal"`＋fd `"\n/exit\n"` 依序讀出三行。
   - `stdin_gate` 測試補 `has_pending`。
   - 整合測試 `crates/oh-my-moda-cli/tests/sa110_goal_resume.rs`（實際二進位對 127.0.0.1 stub）：(a) 卡死保護後 goal 仍 active，`--resume` 後 `/goal` 顯示 `Status: Active`、`Elapsed` <5s，transcript 有 set、not_yet_met；(b) Met 後 transcript 依序是 `["set","achieved"]`，resume 後顯示 `Status: Met`，`/goal clear` 後再 resume 顯示 `No goal set.`。

## 未做（依範圍規則）
- **AC-091-05**（背景 subagent check-in、主動 check-in 計時器）：PM 判定依賴 SA-191（背景工作機制），SA-191 部署後重驗，本輪不實作。
- 評估器把條件文字誤判為已達成：PM 裁決屬模型判斷品質，不列缺陷。
- 互動模式未採用 `OMMD_MODEL`：已登錄 D-056，不重複。

## 驗證
- `cargo check --workspace --tests`：Finished，無錯誤。
- `cargo test --workspace --no-fail-fast`（合併 main 後）：1771 passed、5 failed，5 個失敗都在 `d060_max_tokens`，本 PR 沒改到：
  - `oh-my-moda-cli` tests/d060_max_tokens（3 個）：本機沒有 `OMMD_MODEL` 時出現 `no model configured`；以 `OMMD_MODEL=test-model` 重跑 3 passed。
  - `oh-my-moda-model` tests/d060_max_tokens（2 個：f_moda_*）：`generate: no model configured`。本 PR 沒有改 model crate；main CI（6f71db8e0）是 success。CI 為最終判定。
- `scripts/py/module_lint.py`：MODULE-LINT OK 465（interactive.rs 仍是 792 行，`interactive_loop` 沒有變長）。

## 驗收條件（qa 重驗）
- #6：設 goal 讓它保持 active → `/exit` → `--resume <id>` → `/goal` 顯示原條件、`Status: Active`，Elapsed 從 0 起算。
- #1：goal 達成後，`~/.moda/sessions/<id>.messages.jsonl` 有 `"type":"goal","event":"achieved"` 一行。
- goal 迴圈中連續輸入兩行（例：`/goal stop`、`/goal`）：迴圈結束後兩行依序處理，最後顯示 `No goal set.`。
- goal 相關檔案有改動，#2、#3、#4、#7、#8、#9 需要回歸。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #528 49551a9ebf13424ea8d1ec3f86849335e60c2e97（pr_merge.py）
