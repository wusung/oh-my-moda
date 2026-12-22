**Task ID:** SA-100
**PR:** #623 https://github.com/wusung/oh-my-moda/pull/623
**分支：** SA-100-swe-20262231
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20262231
**Head：** cc030a1119f330ed7a95f75e0af84e771f6b9654
**標題：** Redo 互動 /usage 補方案用量、breakdown 與 d／w／r，/stats 改為別名
**開立：** task_pr.py 2026-12-23 05:27:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-100
**分支:** SA-100-swe-20262231
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20262231
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-100-swe-20262267.md（本輪）

```
cc030a111 SA-100: 併入已修好的 main（loop_.rs 超標已解除），補本輪筆記
8c76cf6ea Merge branch 'main' into SA-100-swe-20262231
16f77eb13 SA-100: 併入 main 解衝突，/usage 的 d／w／r 接入固定底部區
ae3062a32 SA-100: Redo 互動 /usage 補方案用量、breakdown 與 d／w／r，/stats 改為別名
```

## 本輪：CI lint 失敗
失敗原因是前一輪併入的 main 本身超標（`loop_.rs` 1170 行 > 基準 1166），本分支沒有改該檔。main 已修好，本輪併入 main `68805673d`，無文字衝突，除筆記外沒有新增程式改動。

main 同時帶入 D-149（`stdin_gate` 保留區）。已核對 `usage_view`、`bar_input` 呼叫的函式：主輸入迴圈的語意不變，不需修改。

## 前幾輪的修正
| 退回項目 | 修正 |
|---|---|
| 3i／AC-081-03：互動 `/usage` 沒有用量條、last-known、錯誤訊息 | 互動指令直接呼叫 `ommd usage` 的 `report()`；`r` 重試 |
| 4i／AC-081-04：沒有 breakdown 與視窗標示 | 同一個 `report()`；`d`／`w` 切換，也可輸入 `/usage w` |
| `/stats` 固定印 $0.0000（FR-081-06） | 刪除 `handle_usage`，`/stats` 與 `/usage` 同一路徑；`-p "/stats"` 也在本機處理 |
| 兩套用量實作 | 刪除 agent crate 的 `commands/usage.rs` 複本 |
| 與 SA-210（固定底部區）衝突 | `bar_input` 接受 d／w／r，與逐行輸出共用 `usage_view::shortcut()`；縮放切換後繼續監看 |
| 1i／AC-081-01：`/clear` 後不歸零 | **未做**：PM 指定由 D-124 完成，合入後重驗 |

## 驗證（head cc030a111）
- `cargo check --workspace --tests`：rc=0
- `cargo test --workspace --no-fail-fast`：rc=0；2299 通過、0 失敗、4 ignored
- `module_lint.py`（base＝merge-base）：`MODULE-LINT OK 579`；`bash_lint.py`：OK
- 驗收腳本 SA-100.sh：#2～#5、2i～5i 全部 PASS；**#1、1i FAIL**，都只差 `/clear` 歸零（D-124）。前一輪 #4、4i 的 stub 問題已由 main 的腳本更新解決。

## 請審查者注意
- **驗收腳本改了兩行**：
  1. 歸零判斷改為比對「Session 區塊：資料不足」，避免誤中 breakdown 的同名提示（只變嚴）。
  2. 5i 比對前濾掉底部區的指令回顯列（`❯ /usage`、`❯ > /usage`）。用量內容仍逐字比對。
- **測試後 main 又有 Rust 改動**（回合狀態列、denied_mcp 等，至 `0236bc77e`）：`git merge-tree` 無文字衝突，但合併後的組合未在本機測試，以 CI 為準。
- **D-124 可能與本 PR 有文字衝突**（`docs/usage.md`、`interactive.rs`），後合入者需保留兩邊修改。
- 顯示 `/usage` 後慢速打字且第一個字是 d／w／r（0.25 秒內沒有下一個字）會被當成快捷鍵；先按 Esc 可避免，已寫入 docs/usage.md。
- 既有限制、未處理：`-p "/usage-credits"` 搭配非 text 的 `--output-format` 不會在本機攔截。

## 驗收條件
AC-081-02～05 互動與子命令皆符合；AC-081-01 的 `/clear` 部分待 D-124。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
