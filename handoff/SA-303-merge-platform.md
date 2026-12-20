**Task ID:** SA-303
**PR:** #490 https://github.com/wusung/oh-my-moda/pull/490
**分支：** SA-303-swe-20261953
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953
**Head：** 7ed34c9480748fe94777906b1fcdeb770f50cc18
**標題：** SA-303: 互動輸入改為 raw-mode 行編輯器（REQ-285）
**開立：** task_pr.py 2026-12-20 17:49:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** SA-303　**分支：** SA-303-swe-20261953　**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953

## 本次修正（第五次退回：CI FAIL run 50604721473 job=scripts-e2e，head c1330abec，handoff/SA-303-verify-fail.md）
**結論：該 run 的兩個失敗 job 都在 main 上原樣重現，不是本單造成；本輪只合併 main（55 個 commit，無衝突），未改程式碼。**
- **scripts-e2e**：唯一失敗是 `test_swe_facts_multi_wt.MultiWorktree.test_bash_swe_wt`（`swe_wt` 回傳舊 worktree SA-104-swe-1622）。main ea49ffb9f 的 CI run 50605635429 出現**同一個 AssertionError**，main 下一次 run（50608859392）scripts-e2e 通過；本機在本分支連跑 5 次都 OK → 屬偶發。本單對 `scripts/` 只改 `module-baseline.json` 一行（`interactive_loop` 223）。不屬本單範圍、未修，回報 lead（腳本測試的 worktree 選擇在 CI 上偶發）。
- **build-test（同一次 run 也失敗）**：nextest 18 項失敗，與 main cf7f43660 的 run 50608859392（1683 passed、18 failed）**失敗名單 diff 完全相同**：d057_print_permission_mode 4、cli d060_max_tokens 3、sa104 `bg_session_records_output_and_attach_resumes` 1、sa133_unchecked_action 5、sa202 2、sa202_interactive_tools 1、model d060_max_tokens `f_moda_*` 2。這些測試檔與 main 位元組相同（`git diff main` 空），錯誤為 D-064 `no model configured`。注意：main 最新幾次 success 的 run 是只改文件的 run（build-test 被略過），不是 main 綠燈的證據。不屬本單範圍、未修。

### 本輪驗證
- `cargo check --workspace --tests`：通過。`python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 462；與 main 相比基準檔只差 `interactive_loop` 223 一行。
- `cargo test --workspace --no-fail-fast`：127 個 target ok，合計 1736 passed、18 failed（就是上面那 18 項，main 同樣失敗）。本單相關全部通過：req285_ctrl_keys 5、req285_echo_edit 4、req285_non_tty 4、req285_restore 6、req285_typeahead_paste 3、sa118_interrupt 5、sa201_paste_collapse 4、sa096_statusline 5。

### Commits
```
7ed34c948 SA-303: 合併 main（無衝突）；CI 失敗（scripts-e2e test_bash_swe_wt 偶發、build-test 18 項）於 main 同樣重現，非本單造成，記錄於筆記
e4baf4da3 Merge branch 'main' into SA-303-swe-20261953
c1330abec SA-303: 合併 main 解 module-baseline.json 衝突（interactive_loop 重算 223）；req285_pty 改用 ptsname_r＋O_CLOEXEC 修並行測試接錯 pty
b942d3c5a SA-303: 合併 main 解衝突（interactive.rs 保留 D-064 block_unset_turn＋SA-118 run_turn；d018 維持刪除，D-064 OMMD_MODEL 移植到 req285 測試 helper）
ecca006d1 SA-303: 合併 main 解 module-baseline.json 衝突（interactive_loop 以 --write-baseline 重算為 226，main.rs::main 依 main 刪除）
c391cb30d Merge branch 'main' into SA-303-swe-20261953
d44a157ff SA-303: 合併 main 解衝突，整合 SA-118 回合中斷與 stdin_gate
648e89f69 SA-303: 互動輸入改為 raw-mode 行編輯器（REQ-285）
```

### 驗收條件
REQ-285 AC-285-01～11（對照表見以下前一輪說明，未變）。

---
（以下為前一輪 PR 說明）

**Task ID：** SA-303　**分支：** SA-303-swe-20261953　**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953

## 本次修正（第四次退回：與 main 衝突，head b942d3c5a，handoff/SA-303-verify-fail.md）
以 `git merge main`（不 rebase；main 新增 51 個 commit）解衝突：
- **文字衝突只有 `scripts/module-baseline.json` 的 `interactive_loop`**（本單 226 vs main 238，D-057 PR #476）。處置：取 main 版後跑 `module_lint.py --write-baseline` 重算為 223；與 main 相比基準檔只差這一行。`interactive.rs` 自動合併（D-057 的 `apply_permission_mode` 一行）。
- **語意檢查**：`git diff b942d3c5a...main -- crates` 的 stdin 相關新增只有 D-057 測試檔的子程序 `Stdio::null()`；無 termios／`stdin_gate`／`turn_interrupt` 改動。

## 附帶修正：req285 PTY 測試在並行時接錯 pty（本單測試 helper）
- 現象：全套測試中 `req285_restore` 的 ac08b（exit 0 後 ICANON/ECHO 仍關）、ac08e（`prompt never appeared; output: ""`）失敗，單獨重跑通過。並行壓測（同一 test binary 72 次、每次 6 執行緒）重現 1 次：ac08c 的 pty 收到兩個 ommd 的輸出，ac08e 無輸出。
- 根因：`tests/req285_pty/mod.rs` 用 `libc::ptsname`（回傳共用靜態緩衝區、非 thread-safe），並行測試讀到別的測試的 slave 名稱，子程序接到別人的 pty。
- 修正：改用 `ptsname_r`；master／slave 以 `O_CLOEXEC` 開啟，避免並行 fork 的子程序繼承別的測試的 pty fd。修正後同一壓測 72/72 通過。
- **未修（屬其他任務的測試檔，回報 lead）**：`sa202_interactive_tools.rs:37`、`sa154_interactive_rendering.rs:151`、`d064_default_model.rs:229`、`sa096_statusline.rs:58`、`d023_interactive_tool_rendering.rs:194`、`sa201_paste_collapse.rs:117` 同樣使用 `libc::ptsname`，有相同並行風險。

### 本輪驗證
- `cargo check --workspace --tests`：通過。`python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 452。
- `cargo test --workspace --no-fail-fast`：132 個 test target，合計 1700 passed、18 failed；本單相關全通過：req285_ctrl_keys 5、req285_echo_edit 4、req285_non_tty 4、req285_restore 6、req285_typeahead_paste 3、sa118_interrupt 5、sa201_paste_collapse 4、sa096_statusline 5。
- **18 項失敗不是本單造成（測試檔與 main 位元組相同，錯誤為 D-064 的 `no model configured`，測試未設 `OMMD_MODEL`），未修：** d057_print_permission_mode（4，本輪 main 新增）、sa133_unchecked_action（5）、sa202（3）、cli d060_max_tokens（3）、model d060_max_tokens `f_moda_*`（2）、sa104 `bg_session_records_output_and_attach_resumes`（1）。

### Commits
```
c1330abec SA-303: 合併 main 解 module-baseline.json 衝突（interactive_loop 重算 223）；req285_pty 改用 ptsname_r＋O_CLOEXEC 修並行測試接錯 pty
b942d3c5a SA-303: 合併 main 解衝突（interactive.rs 保留 D-064 block_unset_turn＋SA-118 run_turn；d018 維持刪除，D-064 OMMD_MODEL 移植到 req285 測試 helper）
ecca006d1 SA-303: 合併 main 解 module-baseline.json 衝突（interactive_loop 以 --write-baseline 重算為 226，main.rs::main 依 main 刪除）
c391cb30d Merge branch 'main' into SA-303-swe-20261953
d44a157ff SA-303: 合併 main 解衝突，整合 SA-118 回合中斷與 stdin_gate
648e89f69 SA-303: 互動輸入改為 raw-mode 行編輯器（REQ-285）
```

### 驗收條件
REQ-285 AC-285-01～11（對照表見以下前一輪說明，未變）。

---
（以下為前一輪 PR 說明）

**Task ID：** SA-303　**分支：** SA-303-swe-20261953　**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953

## 本次修正（第三次退回：與 main 衝突，head ecca006d1，handoff/SA-303-verify-fail.md）
以 `git merge main`（不 rebase；main 新增 122 個 commit）解衝突，衝突 2 檔皆來自 D-064（PR #497，未設模型不送請求）：
- **`crates/oh-my-moda-cli/src/interactive.rs` `handle_input_line`**：兩邊都保留——先 `setup::model_unset::block_unset_turn`（D-064），再 `goal_loop::run_turn`（SA-118／REQ-285 FR-285-06 可中斷回合）。
- **`tests/d018_input_echo.rs`（modify/delete）**：本單已把它改寫為 `req285_*`，維持刪除；main 對它的改動（D-064：PTY 測試明確設 `OMMD_MODEL=moda`）移植到取代檔 `tests/req285_pty/mod.rs`（PTY 環境）與 `tests/req285_non_tty.rs`（`env_clear` 的管線環境）。
- 語意檢查：`git diff ecca006d1...main -- crates` 無 stdin／termios／`stdin_gate`／`turn_interrupt` 相關新增（唯一 stdin 改動是子程序 `Stdio::null()`）。
- `module-baseline.json` 無衝突；與 main 相比仍只差 `interactive_loop` 226 一行。

### 本輪驗證
- `cargo check --workspace --tests`：通過。`python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 447。
- `cargo test --workspace --no-fail-fast`：合計 1686 passed、14 failed；本單測試全通過：req285_ctrl_keys 5、req285_echo_edit 4、req285_non_tty 4、req285_restore 6、req285_typeahead_paste 3、sa118_interrupt 5、sa201_paste_collapse 4、sa096_statusline 5。
- **14 項失敗不是本單造成，main 本身就會失敗（不在本單範圍、未修）：** `oh-my-moda-cli` d060_max_tokens（3）、sa104_background_flow `bg_session_records_output_and_attach_resumes`（1）、sa133_unchecked_action（5）、sa202（2）；`oh-my-moda-model` d060_max_tokens `f_moda_*`（2）。測試檔與 main 位元組相同（`git diff main` 空），錯誤為 D-064 的 `no model configured`（測試未設 `OMMD_MODEL`）。在 main（ace979cf2）的 detached worktree 實跑，結果完全相同：cli d060 0/3、sa104 2 passed 1 failed、sa133 0/5、sa202 1 passed 2 failed、model d060 6 passed 2 failed。應由 D-064 後續單補這些測試的模型設定。

### Commits
```
b942d3c5a SA-303: 合併 main 解衝突（interactive.rs 保留 D-064 block_unset_turn＋SA-118 run_turn；d018 維持刪除，D-064 OMMD_MODEL 移植到 req285 測試 helper）
ecca006d1 SA-303: 合併 main 解 module-baseline.json 衝突（interactive_loop 以 --write-baseline 重算為 226，main.rs::main 依 main 刪除）
c391cb30d Merge branch 'main' into SA-303-swe-20261953
d44a157ff SA-303: 合併 main 解衝突，整合 SA-118 回合中斷與 stdin_gate
648e89f69 SA-303: 互動輸入改為 raw-mode 行編輯器（REQ-285）
```

### 驗收條件
REQ-285 AC-285-01～11（對照表見以下前一輪說明，未變）。

---
（以下為前一輪 PR 說明）

**Task ID：** SA-303　**分支：** SA-303-swe-20261953　**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953

## 本次修正（第二次退回：與 main 衝突，head c391cb30d，handoff/SA-303-verify-fail.md）
以 `git merge main`（不 rebase；main 新增 130 個 commit）解衝突：
- **文字衝突只有 `scripts/module-baseline.json`**：本單 `interactive_loop` 226 vs main 241，以及 main 已刪除的 `main.rs::main`（SA-104 拆出 daemon）。處置：取 main 版後跑 `module_lint.py --write-baseline` 重算 → `interactive_loop` 下修為 226、`main.rs::main` 維持刪除；與 main 相比基準檔只差這一行。
- **語意檢查（同期合入、碰 stdin／終端／中斷者）**：
  - SA-096 statusLine（REQ-076）：`repl_bottom_prompt` 先印狀態列與提示框再交給行編輯器；就地改寫用 ESC 7／ESC 8 存回游標、不改輸入列；raw 會話保留 OPOST，`writeln!` 不變階梯。`read_stdin_units` 的 `LeavePromptOnDrop` 與 `line_editor::next_line` 並存。
  - SA-104 背景會話：`ommd stop <id>` 經 `turn_interrupt::request_stop`，raw 分支的 `wait_source` 仍每 200ms 輪詢 stop 要求；daemon／respawn 的 stdin 為 /dev/null（非 TTY → 不進 raw）。
  - 無需改程式碼。

### 本輪驗證
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：127 個 test target 全部 `test result: ok`，合計 1670 passed、0 failed（前輪的 `run_install_commands_aggregates_any_failure` 偶發失敗本輪未出現）。
- 重點：req285_*（22 項）、sa118_interrupt 5、sa201_paste_collapse 4、sa096_statusline 5、sa104_background_flow 3、background_mode 3 全通過。
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK。

### Commits
```
ecca006d1 SA-303: 合併 main 解 module-baseline.json 衝突（interactive_loop 以 --write-baseline 重算為 226，main.rs::main 依 main 刪除）
c391cb30d Merge branch 'main' into SA-303-swe-20261953
d44a157ff SA-303: 合併 main 解衝突，整合 SA-118 回合中斷與 stdin_gate
648e89f69 SA-303: 互動輸入改為 raw-mode 行編輯器（REQ-285）
```

---
（以下為前一輪 PR 說明）

## 本次修正（PR 退回：與 main 衝突，handoff/SA-303-verify-fail.md）
以 `git merge main` 解衝突（不 rebase）。衝突 5 檔來自同期合入的 SA-118（PR #480，REQ-109 回合中斷），兩邊各自新增了「會話中途讀一行」入口與回合中斷路徑；除文字衝突外有語意衝突：SA-118 的 Esc 監看器在回合中讀 stdin 並暫改 termios，會與 raw 會話的讀鍵執行緒搶 stdin。整合方式：
- **確認提示讀行統一用 `oh_my_moda_ui::stdin_gate`**（main 版）：本單的註冊機制併入 `stdin_gate::set_reader`（`oh-my-moda-ui/src/stdin_gate.rs`），刪除 `oh-my-moda-agent/src/stdin_line.rs`；classifier／loop_／enter／exit_worktree 取 main 版，`session_helpers.rs` 改用 `stdin_gate`。`exit_plan_mode.rs`、`ui/input.rs` 也因此在 raw 會話中由行編輯器讀。
- **回合中斷一律走 SA-118 `goal_loop::run_turn`**（interactive.rs 取 main 版；`/goal` 自動續行回合同樣適用）。移除 `line_editor::interruptible`，改為 `line_editor::arm_turn_keys()`：`turn_interrupt::run` 在行編輯器已啟動時不啟動 `EscWatch`，改輪詢讀鍵執行緒回報的中斷鍵：Ctrl-C → `Person{channel:"signal"}`（raw 下 ISIG 關，與 SIGINT 同義）、單獨 Esc → `Person{channel:"keyboard"}`（AC-109-01）。中斷訊息改為 SA-118 的 `Interrupted · by user (…)`，並觸發 `Interrupt` hook。
- 測試：`req285_ac06_ctrl_c_interrupts_running_turn` 改驗 `Interrupted · by user (signal)`；新增 `req285_esc_interrupts_running_turn_in_raw_session`。
- 第二次 `merge main`（D-052 PR #484）無衝突；D-052 的 `.mcp.json` 核准詢問只在 setup 階段（進入 raw 之前）讀 stdin，不受影響。

### 本輪驗證
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：119 個 test target 中 118 個 ok；唯一失敗同前輪 `oh-my-moda-cli --bin ommd` 的 `commands::plugin::install::tests::run_install_commands_aggregates_any_failure`（未改動區域），整個 bin 重跑 2 次皆 `test result: ok. 257 passed; 0 failed`。
- req285_*（23 項）、sa118_interrupt（5 項）、sa201_paste_collapse（4 項）全通過。
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK。


---
（以下為原 PR 說明；Lead 裁決 2／3 的 `interruptible`、`stdin_line` 落點已由上述整合取代）

## 摘要
互動模式（stdin 為 TTY）輸入改為 ommd 自行逐鍵讀取的 raw-mode 行編輯器（REQ-285），取代 D-018 cooked mode。只做輸入層；不做游標移動、歷史、選單、補全。非 TTY 走現行 `line_input` 整行讀取，不變。

**大量刪除：** `tests/d018_input_echo.rs`（412 行）整檔改寫為 `tests/req285_*.rs`（對應見下表）；`interactive.rs` 刪除 TTY 專用的 drain 併行與 bracketed paste 開關（改由 line_editor 負責），793 → 741 行。

## Lead 裁決 1～6 落點
| 裁決 | 落點 |
|---|---|
| 1 crossterm＋自寫緩衝／重繪 | 按鍵事件型別用 crossterm `KeyEvent`／`KeyCode`（`line_editor/decode.rs`）；緩衝 `buffer.rs`、重繪 `draw.rs` 自寫；無新增外部相依（cli 新增 workspace 內部 crate `oh-my-moda-mcp` 路徑相依，供 signal handler 清理 MCP 子程序）。**偏離說明：** ① 位元組解碼不用 `crossterm::event::read`：0.29 的 mio 事件源在 stdin EOF／掛斷時 `read` 回 0 或 EIO 會原地空轉、不回報 EOF（`crossterm-0.29.0/src/event/source/unix/mio.rs:95-115`），AC-285-08(d) 無法成立；② raw 用 termios 直接設（`term.rs:49-52`）而非 `enable_raw_mode`：後者 cfmakeraw 關 OPOST，會話中所有 `println!` 會變階梯狀 |
| 2 整個 session 保持 raw、讀鍵執行緒緩衝 type-ahead | `line_editor/reader.rs:129` `read_loop`；`mod.rs:44` `start()` 於第一個提示進入 raw；回應期間按鍵只入佇列不回顯，下一個提示由 `edit.rs` 畫進輸入列 |
| 3 ISIG 關、Ctrl-C 對應中斷 | `term.rs:49`；`reader.rs:88` `push`（非讀取中＋有進行中回合 → 送中斷）；`mod.rs:92` `interruptible`；接線 `interactive.rs:421`。原本互動模式沒有「中斷回合」：SIGINT 只由 `oh-my-moda-mcp/src/child_registry.rs:154-169` 清 MCP 子程序後 re-raise（程序結束） |
| 4 RAII guard＋panic hook、離開送 `ESC[?2004l` | `mod.rs:124` `SessionGuard`（`interactive.rs:73`）；`term.rs:101` `install_hooks`：atexit、panic hook、SIGTERM／SIGHUP／SIGINT handler（鏈結原 handler；原為預設時代為 `shutdown_all` MCP 子程序）；`term.rs:65` `restore` 只用 async-signal-safe 呼叫 |
| 5 非 TTY 不動 | `mod.rs:30` `next_line`：非 TTY（與非 unix）直接 `line_input::next_stdin_line` |
| 6 bracketed paste 交 REQ-201 路徑 | `decode.rs:146` 解出完整貼上；`buffer.rs:112` 送出時包回 `ESC[200~…ESC[201~`，`process_stdin_line` 的「同次讀取完整貼上」分支處理（折疊／不拆提交）；`sa201_paste_collapse.rs` 4 項通過 |

會話中途的 stdin 讀取（權限 y/n、classifier 確認、EnterWorktree／ExitWorktree 確認、`/resume` 選單）改走新的 `oh-my-moda-agent/src/stdin_line.rs`，raw 時由行編輯器讀（`mod.rs:74` `reply_line`），否則退回 `stdin().read_line`：`loop_.rs:668`、`classifier.rs:390`、`enter_worktree_tool.rs:119`、`exit_worktree_tool.rs:91`、`session_helpers.rs:219`。

## FR／AC 對照
| 項目 | 實作 | 測試 |
|---|---|---|
| FR-285-01 raw 範圍 | `term.rs:38` `enter_raw`、`mod.rs:30` | `req285_restore::*`（提示時 slave ICANON/ECHO 皆關）、`req285_non_tty::*` |
| FR-285-02 / AC-285-01 逐鍵回顯 | `edit.rs` `handle`（Char 立即回顯） | `req285_echo_edit::req285_ac01_per_key_echo_visible_before_enter` |
| FR-285-03 / AC-285-02、03 Backspace／UTF-8 | `buffer.rs:20` `char_width`、`buffer.rs:95` `backspace`、`decode.rs:107` `utf8` | `req285_ac02_backspace_edits_line`、`req285_ac03_utf8_backspace_whole_chars`（測試內簡易終端模型 `req285_pty::screen` 重建畫面）；單元 `decode::tests::utf8_*`、`buffer::tests::*` |
| FR-285-04 / AC-285-04 type-ahead | `reader.rs`、`edit.rs:133` `enter`（batch 判斷貼上爆發） | `req285_typeahead_paste::req285_ac04_type_ahead_during_response`、`req285_pretyped_before_raw_echoed_once`；`sa154::ac154_multi_line_pretype_in_order` |
| FR-285-05 / AC-285-05 bracketed paste | `term.rs` PASTE_ON/OFF、`decode.rs:146`、`buffer.rs:81` | `req285_ac05_bracketed_paste_single_submission`、`sa201_*` |
| FR-285-06 / AC-285-06 Ctrl-C | `edit.rs:147` `ctrl_c`、`mod.rs:92` | `req285_ctrl_keys::req285_ac06_idle_ctrl_c_clears_then_double_exits`、`req285_ac06_ctrl_c_interrupts_running_turn` |
| FR-285-07 / AC-285-07 Ctrl-D | `edit.rs:169` `ctrl_d`（800 ms 以讀到時間計） | `req285_ac07_ctrl_d_twice_within_window_exits`、`req285_ac07_ctrl_d_after_window_only_hints_again` |
| FR-285-08 / AC-285-08 還原 | `term.rs:65`、`term.rs:101`、`mod.rs:124`；外部程式 `mod.rs:138` `suspend()`（目前會話內無 `!` shell／`$EDITOR`，API 備用） | `req285_restore::req285_ac08{a,b,c,e,f}_*`（tcgetattr ICANON+ECHO＋最後 `ESC[?2004l`）；(f) 環境變數 `OMMD_TEST_PANIC_ON_SUBMIT`（`edit.rs:24`）；(d) 見下 |
| FR-285-09 / AC-285-09 未支援按鍵 | `decode.rs:127` `escape`、`decode.rs:158` `csi`；`edit.rs:129` 丟棄 | `req285_ac09_unsupported_keys_discarded`；單元 `decode::tests::arrows_tab_esc_fully_consumed` |
| FR-285-10 render 合約 | `render.rs:7-20` | — |
| AC-285-10 非 TTY 不變 | `mod.rs:30` | `req285_non_tty::*`（管線、`--interactive` 管線、D-020 exit 1、TTY 上 `-p` 不輸出 `ESC[?2004h` 且 termios 不變） |
| AC-285-11 | — | `cargo test --workspace --no-fail-fast` 全綠（見下） |

**AC-285-08(d) 說明：** raw（非 canonical）下 tty 只有掛斷（關閉 master）才會 EOF；掛斷後 slave 的 `tcgetattr` 一律 EIO（實測 `Input/output error (os error 5)`），termios 無從檢查。`req285_ac08d_stdin_eof_ends_session_cleanly` 驗 EOF 路徑本身：子程序忽略 SIGHUP、關閉 master → 讀鍵執行緒回報 EOF → 經 SessionGuard 正常結束、exit 0；為此 `Goodbye!` 改為寫入失敗不 panic（`interactive.rs:230`，原 `println!` 在掛斷後 panic 成 exit 101）。

## d018 測試改寫對應（AC-285-11）
| 原 d018_input_echo.rs | 新測試 |
|---|---|
| d018_per_key_echo_visible_before_enter | req285_echo_edit::req285_ac01_per_key_echo_visible_before_enter |
| d018_backspace_edits_line | req285_echo_edit::req285_ac02_backspace_edits_line（不再斷言核心回顯 `\x08`，改驗重建畫面 `> 2+3=!`） |
| d018_pretyped_input_not_double_echoed | req285_typeahead_paste::req285_ac04_type_ahead_during_response＋req285_pretyped_before_raw_echoed_once |
| d018_echo_restored_after_session_exit | req285_restore::req285_ac08a_restored_after_exit_command |

## 驗證
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：112 個 test target 中 111 個 ok；唯一失敗 `oh-my-moda-cli --bin ommd` 的 `commands::plugin::install::tests::run_install_commands_aggregates_any_failure`（未改動區域），單獨重跑與整個 bin 重跑 2 次皆 245 passed。
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK；`--write-baseline` 下修（interactive_loop 241 → 226）。
- 時序：AC-04 兩行 type-ahead 分兩次寫入、間隔 300 ms（同一次讀取的多行依 REQ-201 AC-201-05 視為貼上，間隔是讓兩行成為兩次讀取）；AC-07 第二次 Ctrl-D 間隔 1200 ms（受測行為本身以 800 ms 定義）。其餘等待一律為輸出／請求比對＋逾時。

## 已知限制
- 游標固定行尾；輸入超過一行寬度時以退格抹除不會跨列（游標移動屬後續 REQ）。
- `/copy` 選單（`copy_command.rs:173`）仍直接鎖 stdin，raw 會話中與讀鍵執行緒競爭，未納入本單。
- panic hook 對被 tokio 捕捉的 task panic 也會還原 termios（之後 session 以 cooked 繼續）。
- Windows 不進 raw，維持整行讀取（`cfg(unix)`，D-040 先例）。
