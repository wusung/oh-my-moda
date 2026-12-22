**Task ID:** SA-100
**PR:** #623 https://github.com/wusung/oh-my-moda/pull/623
**分支：** SA-100-swe-20262231
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20262231
**Head：** ae3062a3267d11e7dfb589e713d8377269cb3325
**標題：** Redo 互動 /usage 補方案用量、breakdown 與 d／w／r，/stats 改為別名
**開立：** task_pr.py 2026-12-22 23:10:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-100
**分支:** SA-100-swe-20262231
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20262231
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-100-swe-20262231.md

```
ae3062a32 SA-100: Redo 互動 /usage 補方案用量、breakdown 與 d／w／r，/stats 改為別名
```

## 退回原因與修正
範圍依 backlog SA-100 列（PM 2026-12-22 核對 main）。

| 退回項目 | 修正 |
|---|---|
| 3i／AC-081-03：互動 `/usage` 沒有用量條、last-known、錯誤訊息，GET /usage 0 次 | 互動指令直接呼叫 `ommd usage` 的 `report()`（plan.rs）；`r` 重試 |
| 4i／AC-081-04：沒有 breakdown 與視窗標示 | 同一個 `report()`（breakdown.rs）；按 `d`／`w` 切換，不必按 Enter；也可輸入 `/usage w` |
| `/stats` 固定印 $0.0000（FR-081-06） | 刪除 `handle_usage`，`/stats` 與 `/usage` 同一路徑；`-p "/stats"` 也在本機處理 |
| 兩套用量實作 | 刪除 agent crate 的 `commands/usage.rs` 複本 |
| 1i／AC-081-01：`/clear` 後不歸零 | **未做**：PM 指定由 D-124 完成，合入後重驗 |
| 子命令 #1～#4 | **不需改碼**：v0.8.0 略過 #506 所致，main 已有 |

## 驗證
- `cargo check --workspace --tests`：rc=0
- `cargo test --workspace --no-fail-fast`：rc=0，157 組、2089 通過、0 失敗、1 ignored
- `module_lint.py --base main`：MODULE-LINT OK
- 新增 `tests/sa100_interactive_usage.rs`（真實 pty＋stub）：方案用量、breakdown、別名、d／w／r、429 有無快照、一般打字不被快捷鍵吃掉、`-p` 0 筆模型請求
- 驗收腳本 SA-100.sh 本機實跑：#2～#5、2i～5i PASS；**#1、1i FAIL**，只差 `/clear` 歸零（D-124）

## 請審查者注意
- **驗收腳本改了一行**：歸零判斷原本比對「資料不足」，會誤中 breakdown 的同名提示，使 #1、1i 在花費未歸零時仍 PASS。改為比對「Session 區塊：資料不足」，只變嚴。
- **與 D-124 有文字衝突**（`docs/usage.md`、`interactive.rs`），後合入者需解；兩邊的修改都要保留。D-124 的 `set_session` 仍有效：`/usage` 經 `SlashCommandHandler::session_id()` 取目前會話。
- 顯示 `/usage` 後，若慢速打字且第一個字是 d／w／r（0.25 秒內沒有下一個字），會被當成快捷鍵；先按 Esc 可避免，已寫入 docs/usage.md。
- 既有限制、未處理：`-p "/usage-credits"` 搭配非 text 的 `--output-format` 不會在本機攔截。

## 驗收條件
AC-081-02～05 互動與子命令皆符合；AC-081-01 的 `/clear` 部分待 D-124。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
