**Task ID:** SA-100
**PR:** #623 https://github.com/wusung/oh-my-moda/pull/623
**分支：** SA-100-swe-20262231
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20262231
**Head：** 5fda4b40697690dd984666c01451e9ca75fe425d
**標題：** Redo 互動 /usage 補方案用量、breakdown 與 d／w／r，/stats 改為別名
**開立：** task_pr.py 2026-12-23 08:44:38（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-100
**分支:** SA-100-swe-20262231
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20262231
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-100-swe-20262290.md（本輪）

```
5fda4b406 Merge branch 'main' into SA-100-swe-20262231
db7e3db54 SA-100: 補本輪筆記（接續合併、背景測試的訊號設定）
ae02a7b9b Merge branch 'main' into SA-100-swe-20262231
a63d99459 Merge branch 'main' into SA-100-swe-20262231
cc030a111 SA-100: 併入已修好的 main（loop_.rs 超標已解除），補本輪筆記
8c76cf6ea Merge branch 'main' into SA-100-swe-20262231
16f77eb13 SA-100: 併入 main 解衝突，/usage 的 d／w／r 接入固定底部區
ae3062a32 SA-100: Redo 互動 /usage 補方案用量、breakdown 與 d／w／r，/stats 改為別名
```

## 本輪：解與 main 的衝突
唯一的衝突是 agent crate 的 `commands/usage.rs`：本分支刪除，main 的 D-103 修改（補 `HistoryEntry::Injected` 分支）。維持刪除，因為保留的 CLI 版 `usage.rs`、`breakdown.rs` 已由 main 補上同一分支。

之後再併兩次 main（最後一次含 D-084、SA-173 與 PR #672 的 d052 修正），都沒有衝突。除筆記外沒有新增程式改動。

## 前幾輪的修正
| 退回項目 | 修正 |
|---|---|
| 3i／AC-081-03：互動 `/usage` 沒有用量條、last-known、錯誤訊息 | 互動指令直接呼叫 `ommd usage` 的 `report()`；`r` 重試 |
| 4i／AC-081-04：沒有 breakdown 與視窗標示 | 同一個 `report()`；`d`／`w` 切換，也可輸入 `/usage w` |
| `/stats` 固定印 $0.0000（FR-081-06） | 刪除 `handle_usage`，`/stats` 與 `/usage` 同一路徑；`-p "/stats"` 也在本機處理 |
| 兩套用量實作 | 刪除 agent crate 的 `commands/usage.rs` 複本 |
| 與 SA-210（固定底部區）衝突 | `bar_input` 接受 d／w／r，與逐行輸出共用 `usage_view::shortcut()`；縮放切換後繼續監看 |
| 1i／AC-081-01：`/clear` 後不歸零 | **未做**：PM 指定由 D-124（#613，尚未合入）完成，合入後重驗 |

## 驗證（head 5fda4b406）
- `cargo check --workspace --tests`：rc=0
- `cargo test --workspace --no-fail-fast`（分兩組並行，另跑 doc test）：rc 皆 0；2588 通過、0 失敗、4 ignored
- `module_lint.py --base main`：`MODULE-LINT OK 647`；`bash_lint.py`：`BASH-LINT OK 2`
- 驗收腳本 SA-100.sh：#2～#5、2i～5i 全部 PASS；**#1、1i FAIL**，都只差 `/clear` 歸零（D-124）

## 請審查者注意
- **驗收腳本改了兩行**：
  1. 歸零判斷改為比對「Session 區塊：資料不足」，避免誤中 breakdown 的同名提示（只變嚴）。
  2. 5i 比對前濾掉底部區的指令回顯列（`❯ /usage`、`❯ > /usage`）。用量內容仍逐字比對。
- **D-124 可能與本 PR 有文字衝突**（`docs/usage.md`、`interactive.rs`），後合入者需保留兩邊修改。
- **與 D-113（#644，尚未合入）的語意交集**：它的 `endpoint_trust::check_session_start` 只豁免 `-p` 的 `/usage`、`/cost`、`/usage-credits`。兩者都合入後，`-p "/stats"` 與 `-p "/usage d"`／`"/usage w"` 在 endpoint 未受信任時會被拒絕，與 `-p "/usage"` 不一致；後合入者需補上豁免。
- 顯示 `/usage` 後慢速打字且第一個字是 d／w／r（0.25 秒內沒有下一個字）會被當成快捷鍵；先按 Esc 可避免，已寫入 docs/usage.md。
- 既有限制、未處理：`-p "/usage-credits"` 搭配非 text 的 `--output-format` 不會在本機攔截。

## 驗收條件
AC-081-02～05 互動與子命令皆符合；AC-081-01 的 `/clear` 部分待 D-124。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #623 42cf8c8f4bf28b00f0834c346f54524319681494（pr_merge.py）
