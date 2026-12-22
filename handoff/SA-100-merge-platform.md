**Task ID:** SA-100
**PR:** #623 https://github.com/wusung/oh-my-moda/pull/623
**分支：** SA-100-swe-20262231
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20262231
**Head：** 8c76cf6ea6663443b8e9dcbe2352c2f7ac050431
**標題：** Redo 互動 /usage 補方案用量、breakdown 與 d／w／r，/stats 改為別名
**開立：** task_pr.py 2026-12-23 02:38:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-100
**分支:** SA-100-swe-20262231
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20262231
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-100-swe-20262254.md（本輪）、/home/ubuntu/Workspace/oh-my-moda/handoff/SA-100-swe-20262231.md（前一輪）

```
8c76cf6ea Merge branch 'main' into SA-100-swe-20262231
16f77eb13 SA-100: 併入 main 解衝突，/usage 的 d／w／r 接入固定底部區
ae3062a32 SA-100: Redo 互動 /usage 補方案用量、breakdown 與 d／w／r，/stats 改為別名
```

## 本輪：解與 main 的衝突
衝突檔是 `interactive.rs`、`interactive/auto_recap.rs`，對方是 SA-210（固定底部區）。

只解文字衝突不夠：底部區由 `bar_input` 自行讀鍵，`/usage` 後的 d／w／r 在一般大小的終端會失效。修正如下：
- `bar_input.rs`：剛顯示 `/usage` 時接受 d／w／r；背景審查通知、自動 recap 或縮放後仍繼續監看。
- `usage_view.rs`：按鍵判斷抽成 `shortcut()`，底部區與逐行輸出共用；等待期間終端放大會改用底部區。
- `tests/sa100_interactive_usage.rs`：同一組按鍵流程在逐行輸出與底部區各跑一次，另加縮放切換。

## 前一輪：退回原因與修正
| 退回項目 | 修正 |
|---|---|
| 3i／AC-081-03：互動 `/usage` 沒有用量條、last-known、錯誤訊息 | 互動指令直接呼叫 `ommd usage` 的 `report()`；`r` 重試 |
| 4i／AC-081-04：沒有 breakdown 與視窗標示 | 同一個 `report()`；`d`／`w` 切換，也可輸入 `/usage w` |
| `/stats` 固定印 $0.0000（FR-081-06） | 刪除 `handle_usage`，`/stats` 與 `/usage` 同一路徑；`-p "/stats"` 也在本機處理 |
| 兩套用量實作 | 刪除 agent crate 的 `commands/usage.rs` 複本 |
| 1i／AC-081-01：`/clear` 後不歸零 | **未做**：PM 指定由 D-124 完成，合入後重驗 |

## 驗證（head 8c76cf6ea）
- `cargo check --workspace --tests`：rc=0
- `cargo test --workspace --no-fail-fast`：分 lib/bins、整合、doc 三組並行，皆 rc=0；2231 通過、0 失敗、2 ignored
- 驗收腳本 SA-100.sh 原樣實跑：#2、#3、#5、2i、3i、5i PASS；**#1、1i、#4、4i FAIL**
  - #1、1i：只差 `/clear` 歸零（D-124）
  - #4、4i：腳本 stub 仍呼叫 SA-305 已移除的通用 `mcp` 工具（回 `Tool mcp not found`）。暫存副本改呼叫 `mcp__bigdata__query` 後兩項都 PASS。腳本修正由 qa 單 SA-305-acceptance-scripts-qa.md 負責，本 PR 未改

## 請審查者注意
- **lint 目前會 FAIL，不是本 PR 造成**：`module_lint.py --base main` 回報 `loop_.rs 1170 > 基準 1166`，main 本身即如此，本 PR 沒有改該檔。修正單為 MAIN-CI-fail-76e62cc69c36，合入後本分支需再併 main。
- **驗收腳本改了兩行**：
  1. 歸零判斷改為比對「Session 區塊：資料不足」，避免誤中 breakdown 的同名提示（只變嚴）。
  2. 5i 比對前濾掉底部區的指令回顯列（`❯ /usage`、`❯ > /usage`）。用量內容仍逐字比對。
- **D-124 可能與本 PR 有文字衝突**（`docs/usage.md`、`interactive.rs`），後合入者需保留兩邊修改。
- 顯示 `/usage` 後慢速打字且第一個字是 d／w／r（0.25 秒內沒有下一個字）會被當成快捷鍵；先按 Esc 可避免，已寫入 docs/usage.md。
- 既有限制、未處理：`-p "/usage-credits"` 搭配非 text 的 `--output-format` 不會在本機攔截。

## 驗收條件
AC-081-02～05 互動與子命令皆符合；AC-081-01 的 `/clear` 部分待 D-124。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
