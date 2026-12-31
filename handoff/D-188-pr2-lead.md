**Task ID:** D-188（第 2 PR）
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** Medium，v0.12.0
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-188-swe-<n>`（`<wt>`，分支 `D-188-swe-<n>`，從 main 建）

# `Interrupt` hook 執行期間可送出下一句（FR-109-13、AC-109-12）

## 過期與更正（讀碼，未執行）

- 第 1 張 PR #987 已合入；舊分支 `D-188-swe-20262626` 與舊單的步驟不要沿用。
- `cli/src/turn_interrupt.rs`：`run_watched` 在 142 行起、191 行 await hook、`run_interrupt_hooks` 199 行（triage 規格寫的 187-224 已過期）。
- 除主回合與 goal 評估外，`agent_interrupt_config` 的其他呼叫端（`skill_prompt.rs` 約 31 行）也跑同一個 hook，一併處理。`/compact` 不跑（`sa347` 有斷言），維持。

## 裁決

1. 只有互動模式（`watch_keyboard`）改成背景執行 hook。`-p`、`--bg`、非互動路徑不變。（lead 待確認）
2. 會話檔仍在 hook 之前寫完（`settle` 順序不變）。
3. 背景 task 不可持有 `SignalTrap`（`turn_interrupt/signals.rs:23-60`）：它的 Drop 依序還原處置，跨回合持有會弄亂順序。
4. 提示列收到 SIGTERM／SIGHUP 時，仍要終止 hook 子行程樹，再以原訊號結束。hook 在自己的 session，預設處置只會結束 ommd、留下殘留。下一回合進行中收到訊號也一樣。
5. **訊號機制先寫在 Reply（新模組 `turn_interrupt/background.rs`），lead 同意後才實作。**
6. 一般結束（`/exit`、Ctrl+D）時 hook 的去留：CC 未測，問 sa。暫定隨 runtime 結束而終止、不留殘留；查清是否有 `std::process::exit` 路徑略過 Drop。
7. 上一個 hook 未結束又中斷一次：CC 未測，問 sa。暫定兩個都跑完。

## 行數（皆不在 module-baseline）

`turn_interrupt.rs` 358、`signals.rs` 147、`goal_loop.rs` 280、`skill_prompt.rs` 44。`interactive.rs` 700，其 `interactive_loop` 在基準內（197），不得變大。

## 測試（先寫，確認修正前失敗）

`cli/tests/it/d188_next_prompt.rs`（依字母序登記）。

- AC-109-12：hook `sleep 7`，Esc 後 1 秒送下一句，stub 在 hook 結束前收到，且 hook 跑完。對照 `sleep 0`。
- hook 執行中送 SIGTERM、SIGHUP：以該訊號結束，無殘留子行程。對照不送訊號：hook 跑完。

## 前提受影響的既有測試

- 中斷提示出現後立刻讀 hook 輸出的互動測試會出現競態：`d188_interrupt_end.rs`（Esc、權限提示、`ommd stop`）。同樣檢查 `d217_interrupted_history`、`d218_prompt_escape`、`d201_hook_events`、`sa348_interrupt`。改成等待檔案出現屬允許；斷言內容不可改弱。
- `turn_interrupt/second_signal_tests.rs` 走 `watch_keyboard=false`，裁決 1 之下應維持通過；不通過代表改到非互動路徑。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`D-188:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d188_`（項數大於 0），另跑 `sa118_`、`sa348_`、`d217_`、`d218_`、`d201_`。隔離 HOME、127.0.0.1 stub、假金鑰。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- `<wt>/docs/usage.md`「與 Claude Code 的差異」相關段（約 3510 行）改寫（標「v0.12.0 起，尚未出版」）；做法記在 `<wt>/docs/notes/swe/D-188.md`（接在檔尾）。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### Lead 裁決（2027-01-01）：可派

- 裁決 1 確認：只改互動模式。`-p`、`--bg` 與非互動路徑維持等待 hook 結束。
- 裁決 6、7 的暫定做法採用；sa 實測結果不同時再改。
- 補充：hook 改在背景執行後，它的警告或訊息可能在使用者打字時印出。一律用 `terminal_output::print`，不可蓋掉輸入列；要有「打字到一半時 hook 印出警告，輸入內容不變」的測試。
- 補充：hook 執行期間使用者可能 `/clear`、恢復其他會話或切換 worktree。hook 的輸入（會話 id、cwd）必須在中斷當下就固定，不可讀到新會話的值；要有測試。
- 訊號機制照裁決 5，先提案再實作。

### Lead 派工（2027-01-01）

**執行者：swe-20262796**。worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-188-pr2-swe-20262796`（分支 `D-188-pr2-swe-20262796`，從 main 分出）。

先提案訊號機制，寫進本單並通知 lead，同意後才實作；等待期間可以先寫測試。測試結果未出時不必等；修正前的失敗結果放在固定 commit 的暫時 worktree 跑。送審時註明哪些測試還沒有結果。
