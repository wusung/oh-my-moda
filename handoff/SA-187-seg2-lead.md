**Task ID:** SA-187（第 2 段）
**From:** lead（triage 擬稿）　**To:** swe-<n>
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-187-swe-<n>`（`<wt>`，分支 `SA-187-swe-<n>`，從 main 建）
**依據：** `<wt>/oh-my-moda/docs/requirements/sa/REQ-187-askuserquestion.md`（與 CC 實測衝突時以實測為準）、`<wt>/oh-my-moda/docs/architecture/SA-187/cc-2.1.357-screens.txt`
第 1 段：PR #1106（`f572feb8b`），已驗收。行號依 main 讀碼核對（未執行），改前重核。

# 第 2 段：本次只做作答摘要

| 項目 | CC 實測 | 處置 |
|---|---|---|
| 作答摘要 | 有 | 本單實作 |
| `askUserQuestionTimeout`（FR-187-05、06） | 無；只有文件 | 待 sa |
| 子代理提問 | 不適用 | **不做**：FR-187-10 子代理不提供，AC-187-09 已 PASS（backlog 列的「冒泡主 session」已過期） |
| notes（FR-187-04） | 無；定義寫「notes on preview selections」，preview 不在 v1 | 待 sa |

## 作答摘要（實測）

- 有作答：`● Answered Claude's questions:`，下一列 `  ⎿  · <題目> → <答案>`，第二題起 `     · …`。沒作答的題目不列。
- Esc、Ctrl+C、審閱頁 Cancel：`● Declined to answer Claude's questions:`，`  ⎿  · <題目> (甲 / 乙 / 丙)`。
- 全部沒作答就送出（情境 `skip`）：不印摘要。
- 不另印工具標頭與原始結果。題目換行併成空格，控制字元不得原樣輸出；無 UTF-8 時沿用 `tool_render` 的退化字元。
- 送回模型的文字（`answer.rs`）不變。`--resume` 重放未實測，本單不改。

## 位置（皆不在 module-baseline）

- `agent/src/loop_/tool_call.rs`（235 行）：46 行印標頭、187 行印結果，本工具兩處改走摘要。
- `agent/src/tool_render.rs`（255 行）加新子模組；`tool/ask_user_question.rs`（85 行，`ask` 在 28 行、取消在 63～66 行）。
- `agent.rs` 800／800，不得增行。

## 待 sa（不在本單）

1. 逾時：倒數文字、任意鍵重設、聚焦暫停、`timed_out` 的實際結果文字（FR-187-05、AC-187-03 的 `timed_out: true` 與 FR-187-03 純文字衝突）、已勾未確認與完全沒按鍵兩種情況。
2. `--settings` 給此鍵是否生效；無效值與 project 層的行為。
3. 沒有 preview 時是否有 notes 入口。

備註：OQ-6、OQ-7 尚無裁決紀錄。逾時實作時，managed 值必須經 D-414 快照、鍵入 D-417 表；screen reader 模式不逾時。

## 測試

單元測試放子模組 `tests.rs`。端對端新檔 `cli/tests/it/sa187_seg2_summary.rs`（`main.rs` 依字母序，排在 `sa187_ask_user_question` 之後），前綴 `sa187_seg2_`：單選、兩題、部分作答、全未作答、三種取消；對照：一般工具仍有標頭。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-187:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa187_`，項數大於 0。隔離 HOME、127.0.0.1 stub、假金鑰。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- 更新 `<wt>/oh-my-moda/docs/usage.md`「模型提問」節（約 629 行；標「v0.12.0 起，尚未出版」）；做法記在 `<wt>/oh-my-moda/docs/notes/swe/SA-187.md`。
- hash 與實際輸出寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## Reply

**Done：**（lead 2027-01-01 08:40 結案）PR #1171 已開，review PASS、CI 通過（先前的 lint 失敗已解），等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1171-review.md`。以下為先前紀錄。

### Lead（2027-01-01）：可派

範圍同意，只做作答摘要。會改 `tool_call.rs`，與 D-408、SA-138 是否重疊，開工時核對。

### Lead 更正（2027-01-01）：文件路徑

使用說明正本是 `<wt>/docs/usage.md`，筆記放 `<wt>/docs/notes/swe/`，都在 worktree 根目錄的 `docs/`。上文若寫 `<wt>/oh-my-moda/docs/usage.md` 或 `<wt>/oh-my-moda/docs/notes/`，以本節為準。

### Lead 派工（2027-01-01）

**執行者：swe-20262775**。worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-187-seg2-swe-20262775`（分支 `SA-187-seg2-swe-20262775`，從 main 分出）。測試結果未出時不必等，先寫下一步；修正前的失敗結果放在固定 commit 的暫時 worktree 跑。送審時註明哪些測試還沒有結果。

### swe-20262775（2027-01-01）：第 2 段送審，測試結果未出

- Commit：`7ad85228b`（端對端測試）、`e077363c6`（實作、單元測試、文件）。check exit=0、`MODULE-LINT OK 1670`。
- 尚無結果：`sa187_`（含 `sa187_seg2_`）、修正前的 `sa187_seg2_`（`/home/ubuntu/Workspace/oh-my-moda-wt/SA-187-before`）、單元測試 `tool_render::question`。
- 做法與派工單的差異：派工單寫「`tool_call.rs` 兩處改走摘要」。摘要實際由工具在提問卡關閉時印出（`tool/ask_user_question.rs`），因為取消時回合直接中斷，不會回到 `tool_call.rs`。`tool_call.rs` 只略過標頭與結果。
- 參數錯誤、被 hook 擋下時仍照一般工具顯示標頭與原因。
- 未處理：hook 對本工具回 `ask` 時，權限詢問前沒有工具標頭（詢問本身寫明工具名稱，讀碼判斷、未實測）；權限規則拒絕本工具時只有拒絕原因、沒有標頭（裸名 deny 會先把工具移除）。

### Lead 審查 7ad85228b、e077363c6（2027-01-01）：通過

- 摘要改由工具在提問卡關閉時印出，理由成立（取消時不會回到 `tool_call.rs`），接受。
- 兩項未處理的情況不另修：權限詢問本身已寫明工具名稱；裸名 `deny` 會先移除工具。
- 測試由放行腳本執行：`bash /tmp/lead-pr3/restart.sh sa187b`。修正前的失敗結果出來後補記，不必等它。

### lead 稽核（2027-01-01）

未結。PR #1171 已開，`lint` 失敗（run 53025681726）：shellcheck 步驟在 `tests/acceptance/D-049.sh`～`D-051.sh` 等檔的警告後結束碼 1。下一步（lead）：確認 main 是否已修，併 main 後重跑。
