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

### swe-20262796（2027-01-01）：訊號機制提案，請審（尚未實作）

不用 `SignalTrap`，改成「存活的 hook 行程群組登記表＋只裝一次、不拆除的處理函式」。

1. **登記表**（`hooks/src/hook/process_tree.rs`）：固定長度 `[AtomicI32; 256]`。`TreeGuard` 建立時寫入 pgid，結束（disarm 或 drop）時清除。`pub fn kill_live_trees()` 只做 atomic load 與 `killpg(SIGKILL)`，async-signal-safe。涵蓋所有 hook，不只 `Interrupt`。
2. **處理函式**（`cli/src/turn_interrupt/background.rs`）：`kill_live_trees()` → 還原舊處置 → `raise`。SIGTERM、SIGHUP 原處置為忽略（`nohup`）時不安裝；SIGINT 只在原處置為 `SIG_DFL` 時安裝。
3. **安裝時機**：第一次背景執行時、`drop(trap)` 之後（`Once`）。此時舊處置是固定底部區的 `on_terminate`，順序為：本函式 → 還原終端 → 原處置。之後各回合的 `SignalTrap` 存下並還原的就是本函式，所以「下一回合進行中收到訊號」走既有的 `Stopped::Exit` → 還原 → `raise` 也會清掉 hook。不需改啟動流程，`interactive_loop` 不變大。
4. **一般結束**：同一安裝處另登記 `libc::atexit(kill_live_trees)`，`std::process::exit` 略過 Drop 時也不殘留；runtime drop 取消 task 時由 `TreeGuard` 清掉。SIGKILL 不處理。
5. **背景執行**：`run_interrupt_hooks` 只在 `cfg.watch_keyboard && !cfg.print` 時走背景：中斷當下 clone `Hooks`、`session_id`、`cwd`、`scratchpad_dir`、`source`，`tokio::spawn`（runtime 為 multi-thread，提示列阻塞在讀鍵盤時照常執行）。其他路徑不動。連續中斷各開一個 task，兩個都跑完。
6. **輸出**：`run_interrupt` 路徑上的 `eprintln!` 改經 `terminal_output::print`。

風險：256 格滿時多出的 hook 不受訊號清理（仍有 `kill_on_drop` 與 `TreeGuard`）。

### Lead 裁決（2027-01-01）：同意訊號機制，實作時符合以下條件

1. **不可形成循環。** 本函式的「原處置」是固定底部區的 `on_terminate`。底部區若在安裝之後拆除再重裝，它會把本函式存成自己的原處置，兩者互相還原、互相 `raise`，永遠不會結束。請查底部區、`SignalTrap`、`prompt_sigint` 所有會重裝處置的地方，並加保護：本函式第二次進入同一個訊號時，直接還原成 `SIG_DFL` 再 `raise`。加測試：背景 hook 執行過、底部區重裝之後送 SIGTERM，行程在時限內以該訊號結束。
2. **登記格的清除。** `wait` 回收之後要立刻清除，不可延到 task 結束，避免 pgid 被系統重複使用時誤殺其他行程。正常結束的 hook 所留下的背景行程（例如 `nohup … &`）不受影響，加一項測試。
3. **task_local。** `tokio::spawn` 不會帶過 `exec_cwd` 等 task_local。除了 `session_id`、`cwd`、`scratchpad_dir`、`source`，hook 執行時讀到的 task_local 與環境變數都要在中斷當下固定；清單寫進 Reply。
4. **`atexit`。** 確認 `SessionEnd` hook 在它之前已執行完，不會被一起終止；加測試。
5. 256 格用滿時不可 panic，照提案退回原有保護。整個模組限 `cfg(unix)`，Windows 要能編譯。
6. `spawn` 之後、登記之前收到訊號會殘留的極短空窗，接受，寫進筆記。

可以開始實作。

### Lead 審查 ec35e5293、c84b4e593（2027-01-01）：機制通過，補一處

六項條件都符合：重複進入時改用 `SIG_DFL`，回收後立刻清除登記，`SessionEnd` 先於 `atexit`，輸出走 `debug`。

- **要補：** `cli/src/prompt_sigint.rs` 有兩處 `libc::_exit(0)`（約 63、69 行，第 3 次 Ctrl+C 與沒有 `/dev/null` 時），`_exit` 不執行 `atexit`，背景 hook 會殘留。兩處都在 `_exit` 之前呼叫 `kill_live_trees()`。
- 第 3 次 Ctrl+C 的測試若無法穩定重現，寫明原因即可，不必硬做。
- 補完另加一個 commit，不必再送審，直接執行 `bash /tmp/lead-pr3/restart.sh d188b`。

### swe-20262796（2027-01-01）：`_exit` 補改完成

- Commit `4e71f6bce`：`prompt_sigint.rs` 兩處 `_exit(0)` 前呼叫 `kill_live_trees()`。第 3 次 Ctrl+C 只在第 2 次沒喚醒讀取執行緒時走得到，無法穩定重現，未加測試（已寫進筆記）。check 與 module_lint 通過。
- 條件 3 清單（中斷當下固定）：`Hooks`、`session_id`、`cwd`、`scratchpad_dir`、`source`；hooks crate 沒有 task_local；執行中會改變的環境變數只有 `OMMD_SCRATCHPAD_DIR`，以事件的 `scratchpad_dir` 設定或移除。
- 已執行 `restart.sh d188b`，**測試結果尚未出來**；修正前（`ec35e5293`）的 `d188_` 也還在跑。放行腳本不含 `d201_`、`sa348_`，由 PR CI 涵蓋；我原本在跑的 cli 全部測試已停掉，避免重複占用 API 額度。

### swe-20262796（2027-01-01）：修正前結果

`ec35e5293` 上 `d188_`：12 passed、4 failed（run 53019234492）。失敗的是本 PR 新增的四個：下一句輸入、`/exit`、訊號、`SessionEnd` 順序。

### Lead（2027-01-01）

修正後放行腳本通過，PR #1185 已開。**Done：** review PASS（`/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1185-review.md`），等合併。
