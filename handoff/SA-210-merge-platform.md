**Task ID:** SA-210
**PR:** #598 https://github.com/wusung/oh-my-moda/pull/598
**分支：** SA-210-swe-20262200
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262200
**Head：** bccba4db5bf8a990db1e56db7379006daa7328ec
**標題：** SA-210: 固定底部輸入區（捲動區域＋工作中可輸入）
**開立：** task_pr.py 2026-12-22 22:21:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-210　**分支：** SA-210-swe-20262200　**派工單：** handoff/SA-210-swe-20262200.md、handoff/SA-210-swe-20262208.md、handoff/SA-210-swe-20262220.md（本次修正）
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262200

實作 REQ-207 FR-207-14／FR-207-11：底部 6 列（進度、分隔線、輸入、分隔線、狀態、模式）固定在畫面底部，對話與工具輸出只在上方捲動；模型工作中可輸入。

## 本次修正（review FAIL，head 11cddfc64）
1. **預打的多行被當成一次貼上**
   - 原因：閒置讀取把一次讀到的多行一律視為貼上，沒有區分提示框出現前就已到達的輸入。
   - 修正：顯示提示框前，`bar_input::keep_typed_ahead()` 先把已到達的輸入存入 `stdin_gate` pending，之後走既有的逐行路徑（`burst=false`）。
   - 與退回建議的差異：沒有把 `stdin_pre_typed` 傳進 `bar_input::read`。它整個 session 都是真，會把之後閒置時的貼上也拆開；現在的做法另外涵蓋「turn 結束到提示框出現」之間打的行。
   - 測試（tmux 120x40）：`pretyped_lines_submit_one_by_one`（含兩行相同，以及之後閒置貼上仍為一次提交）、`pretyped_questions_then_exit`（`2+3=?` 兩行加 `/exit`）、`pretyped_ctrl_d_still_exits`、`lines_typed_during_turn_submit_one_by_one`。
2. **Ctrl+C 可能停在 `join`，直到按 Enter**
   - 原因：先等 Esc 監看執行緒結束，才通知提示取消；監看執行緒可能正卡在提示持有的 stdin 鎖。
   - 修正：中斷時在等待監看執行緒結束的期間持續通知提示放棄讀取，也涵蓋取消之後才開始讀的提示。
   - 測試：`race_tests::interrupt_releases_watcher_blocked_by_prompt`，以 `cfg(test)` 同步點固定時序，修正前卡住 15 秒後判失敗。
3. **併入 main**：衝突為 `turn_interrupt.rs` 與 `tests/acceptance/SA-210.sh`。後者採用 main 的 qa 重驗版，移除不再使用的 `sa210_screen.py`。D-112（PR #604）此時尚未合入 main。

## 前次修正（review FAIL，head cf99b04e6）
1. **y/n 提示中按 Ctrl+C（或 `ommd stop`、逾時）後底部區停止更新**
   - 原因：讀答案的執行緒不會隨 turn future 停止；它較晚才結束提示，被 `!BUSY` 擋下，`paused` 與草稿從未還原。
   - 修正：turn 中斷時呼叫新的 `stdin_gate::cancel_prompts()`，讓讀取放棄並歸還 stdin；還原只看 `paused`；`Turn::drop` 另做一次保底還原。
   - 一併解決 review 提到的既有問題：殘留的讀取不再吃掉下一行輸入。只在有登記底部區時生效，其他模式的讀取路徑不變。
   - 測試：`interrupted_permission_prompt_keeps_bar_working`（以 Ctrl+C 驗證；`ommd stop` 與逾時走同一段程式，未另測）。
2. **turn 中縮到小於 20x10 後看不到鍵入的字**
   - 原因：ECHO 只在 turn 開始與結束時切換。
   - 修正：監看器每個週期依底部區是否使用中同步 ECHO；縮小時把已鍵入的字留在對話區；提示收起草稿不再依賴 `active()`。
   - 測試：`shrink_during_turn_restores_echo`。
   - 限制：同一個 turn 內再放大，要到下一次提示框才恢復固定底部區。turn 開始時就放不下的情況維持原行為。

## 驗收條件
- 預打與工作中打的多行逐行、同序提交；bracketed paste 與閒置時一次到達的多行維持一次提交。
- y/n 提示期間按 Ctrl+C，不必按 Enter 就會中斷。
- 權限提示中斷後，草稿回到輸入列；下一輪的進度列、鍵入文字、縮放都正常。
- turn 中縮小後鍵入的字與 y/n 答案可見；先前打的字不併入答案、也不遺失。
- 原有的 `sa210_fixed_bar` 測試維持通過（AC-207-11、AC-207-14）。

## Commits（main..HEAD，不含 merge 帶入的 main commit）
```
bccba4db5 SA-210: 預打與工作中多行逐行提交，中斷時不再卡在提示的 stdin 鎖
9278f9d6e SA-210: 併入 main，解 turn_interrupt.rs 與驗收腳本衝突
11cddfc64 SA-210: 權限提示中斷與 turn 中縮小後，底部區與 ECHO 正確恢復
cf99b04e6 SA-210: 固定底部輸入區（捲動區域＋工作中可輸入）
```

## 畫面（`tmux capture-pane -p` 最後 6 列原文）
```
閒置（120x40，第一列為空白進度列）：

────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
❯
────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
~/work  moda  ctx 0%
⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents

工作中（120x40，stub 模型扣住第二則回覆，先前已輸出 60 列＋工具呼叫）：
✻ Thinking… (1s · ↓ 2.1k tokens)
────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
❯
────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
~/work  moda  ctx 0%
⏵⏵ accept edits on · (shift+tab to cycle) esc to interrupt 0 agents

工作中鍵入 abc：
✻ Thinking… (1s · ↓ 2.1k tokens)
────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
❯ abc
────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
~/work  moda  ctx 0%
⏵⏵ accept edits on · (shift+tab to cycle) esc to interrupt 0 agents

縮放為 80x24（輸入中 draft）：

────────────────────────────────────────────────────────────────────────────────
❯ draft
────────────────────────────────────────────────────────────────────────────────
~/work  moda  ctx 0%
⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents
```

## 做法
- 新模組 `bottom_bar`：捲動區域 DECSTBM，不用 alternate screen，捲出的內容留在終端歷史。
- 閒置輸入（`interactive/bar_input.rs`）改為 cbreak 讀鍵；turn 期間沿用 `esc_watch`→`stdin_gate` pending，ECHO 關閉，由底部區畫出已鍵入文字。
- 縮放以 100ms 輪詢偵測；多行輸入往上長高。
- 還原終端：正常離開、EOF、Ctrl+C、SIGTERM／SIGHUP、Ctrl+Z、`process::exit`、panic（panic 路徑沒有測試）。
- 小於 20x10、大小未知（0x0）、`TERM` 未設或 `dumb` 時退回逐行輸出。

## 行為變更（請審查時留意）
- 使用底部區時，bracketed paste 會留在輸入列等 Enter 才送出（與 Claude Code 相同）；之前多行貼上會立即送出。
- 權限 y/n 提示出現時，打到一半的字先收起、結束後放回，不再被當成答案。
- turn 期間對話區不再有 `Thinking` 轉圈（改在進度列）；中間文字改以 `● ` 開頭，不再印獨立的 `assistant` 列（FR-207-14）。
- 啟動前預打、turn 期間打的多行逐行提交，與 main 相同。提示框出現後一次到達、沒有 bracketed paste 標記的多行仍是一次提交。

## 範圍外但必要的測試修正
- `tests/acceptance/sa210_pty.py`：#590 留下的語法錯誤，且 Enter 從未送出，使驗收腳本的 pty 項目一律 FAIL。
- `tests/d018_input_echo.rs`：`ptsname()` 競態使平行執行偶發失敗（本機 10 次中 4 次），改 `ptsname_r` 後 20 次全過。

## 測試
- `cargo check --workspace --tests` 通過。
- `cargo test --workspace --no-fail-fast`，分三組跑（`--lib --bins`、`--test '*'`、`--doc`）：1319＋786＋1 passed，0 failed；ignored 2，其中 1 個是競態測試的子行程進入點。`d018_per_key_echo_visible_before_enter` 本次通過。
- 修正前失敗、修正後通過：`pretyped_lines_submit_one_by_one`、`pretyped_questions_then_exit`、競態測試。`lines_typed_during_turn_submit_one_by_one` 修正前就通過，作為回歸保護；`pretyped_ctrl_d_still_exits` 在修正後才加入，沒有修正前的結果。
- 新增的測試連同 `interrupted_permission_prompt_keeps_bar_working` 重複 10 次全過。
- `tests/acceptance/SA-210.sh`（main 的 qa 重驗版，本機 stub）：#1～#5、#7～#9、#11、#13～#15 PASS，#10 SKIP；#6 FAIL（完成摘要，backlog 列為下一輪）、#12 FAIL（只有左右鍵移動游標不符，歸 SA-303）。
- `module_lint.py`：MODULE-LINT OK 545。
- `cargo clippy` 與 Windows 編譯**未在本機執行**，以 CI 為準。
- （首輪 cf99b04e6 的結果，本次未重跑）`-p` 輸出與 0.9.0-rc.4 逐位元組相同。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #598 52033923e09bf1baea3c57c3e5db91460a40bc6b（pr_merge.py）
