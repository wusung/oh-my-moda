**Task ID:** SA-210
**PR:** #598 https://github.com/wusung/oh-my-moda/pull/598
**分支：** SA-210-swe-20262200
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262200
**Head：** cf99b04e6152797e7a5e15f72f498b1c319d1498
**標題：** SA-210: 固定底部輸入區（捲動區域＋工作中可輸入）
**開立：** task_pr.py 2026-12-22 19:32:46（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-210　**分支：** SA-210-swe-20262200　**派工單：** handoff/SA-210-swe-20262200.md

實作 REQ-207 FR-207-14／FR-207-11：底部 6 列（進度、分隔線、輸入、分隔線、狀態、模式）固定在畫面底部，對話與工具輸出只在上方捲動；模型工作中可輸入。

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

## 範圍外但必要的測試修正
- `tests/acceptance/sa210_pty.py`：#590 留下的語法錯誤，且 Enter 從未送出，使驗收腳本的 pty 項目一律 FAIL。
- `tests/d018_input_echo.rs`：`ptsname()` 競態使平行執行偶發失敗（本機 10 次中 4 次），改 `ptsname_r` 後 20 次全過。

## 測試
- `cargo check --workspace --tests` 通過。
- `cargo test --workspace --no-fail-fast`（分 CLI 與其他 crate 兩組）：874＋1146 passed，0 failed。
- `sa210_fixed_bar`：10 passed（實作前同檔的 6 個測試全部失敗）。
- `-p` 輸出（stdout、stderr、結束碼）與 0.9.0-rc.4 逐位元組相同（含工具呼叫的 stub 回合）。
- `module_lint.py`：MODULE-LINT OK 528。
- `cargo clippy`：本機被 cargo-gate 擋下，**未執行**，以 CI 為準。Windows 編譯同樣未在本機驗證。
- `SA-210.sh`（離線、無模型）：AC-207-11、14 PASS；2、6 FAIL（2 需要真實模型；6 的 `Completed in` 尚未實作，不在本單範圍）；4 FAIL（腳本以 bypassPermissions 啟動，卻比對無標籤的模式列，既有的預期不符）。
