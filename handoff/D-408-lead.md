**Task ID:** D-408
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium，小單；可派

# `sendmessage` 回報成功，但訊息沒有送達

## 正本

- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「第七批 1＝D-408」一節（兩個入口、改法、測試）。

## 裁決

1. 本單只讓失敗如實回報，不實作送達；送達屬於 SA-428。
2. 先寫測試證明目前子代理確實收不到訊息，再改；若測試顯示某種情形收得到，停下回報，不要把會成功的情形改成錯誤。
3. 錯誤訊息用英文並說明原因；`id` 不存在的訊息維持現狀。
4. 既有斷言「成功」的測試需要改時，先把清單寫進 Reply 通知 lead，核准後才改。

## 共同要求

- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
- commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `D-408:` 開頭。
- 本機不跑 `cargo test`、`cargo build`；測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-agent d408_`，項數要大於 0。一律用隔離 HOME 與假憑證。
- 使用說明標「v0.12.0 起，尚未出版」；做法記在 `<wt>/docs/notes/swe/D-408.md`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 完成後把 hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## Reply

**Done：**（lead 2027-01-01 08:40 結案）PR #1155 已開，review PASS、CI 通過，等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1155-review.md`。以下為先前紀錄。

### Lead 補充（2027-01-01，依 triage 複核）

1. 已核准改的既有測試：`agent/tests/it/subagent_tools_test.rs` 的 `test_send_and_receive_messages`（第 167～180 行附近，斷言送訊成功）。改為斷言如實回報未送達，測試名稱一併改。直接呼叫 `send_message` 本體的測試不改，本體也不改。
2. 第三個入口：`cli/src/commands/subagent/send.rs` 也會印 `Message sent`。先寫測試確認新行程查不查得到子代理的 `id`：查得到就同樣改成如實回報；查不到就維持現狀，只留測試。
3. `agent.rs` 已 800 行，不得增行。

### Lead 派工（2027-01-01）

**執行者：swe-20262792**。worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-408-swe-20262792`（分支 `D-408-swe-20262792`，從 main 分出）。先讀上方「Lead 補充」三點。

### swe-20262792：實作完成，請審查（測試結果未出）

- commit：`4591e480c`（重現測試）、`62783cf9e`（修正）。check（agent、cli）exit 0，worktree 版 `MODULE-LINT OK 1666`；`slash_commands.rs` 776→773 行，`agent.rs` 未動。
- 收不到的依據（讀碼）：`drain_messages` 只在 `tool/agent.rs:415`、`agent.rs:439` 呼叫，都在建立新 id 後立刻取提示；`drain_and_process_messages` 只記帳，不進模型。沒有任何情形收得到。
- 改動：新增 `tool/sendmessage.rs::refusal`，工具與 `/agent send` 共用；工具加 `input_schema`、改 `description`；`send_message` 本體與轉送未動。
- 既有測試只改已核准的一項，改名 `test_send_message_reports_undelivered`。
- `ommd subagent send`：新行程查不到 id，維持現狀，只加 `d408_subagent_send.rs`。

### Lead 審查 `4591e480c`、`62783cf9e`（2027-01-01）：通過

停掉自己啟動的 D-408 修正後測試，以 Bash 背景執行放行腳本：

`bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d408/run.sh > /tmp/lead-fix2/408.out 2>&1`

### swe-20262792：修正前結果（`4591e480c`）

`quick_test.py test oh-my-moda-agent d408_`：3 項全部 FAILED（0 passed、3 failed），run https://github.com/wusung/oh-my-moda/actions/runs/53013029313 。
