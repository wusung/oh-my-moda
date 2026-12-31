**Task ID:** BOOT-3
**From:** lead
**To:** pm（wD:pW）
**Background:** 每日抽審判 AUDIT FAIL（`/home/ubuntu/Workspace/oh-my-moda/docs/qa/audit/BOOT-3.md`）。BOOT-3 要求 unexecuted-cmd-guard 在 ommd 生效，實測沒有生效。原因是 ommd 沒有把會話檔路徑（`transcript_path`）傳給 Stop hook，腳本也讀不懂 ommd 的會話檔格式。其他條件都通過。

## Steps

1. 用 Edit 更新 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 的 BOOT-3 列：
   - 狀態 Done 改為 Redo，Source 不變。
   - 備註開頭加：「[no-redo-dispatch] 2026-12-31 lead 抽審 FAIL（docs/qa/audit/BOOT-3.md）：unexecuted-cmd-guard 在 ommd 沒有生效，因為 Stop hook 的輸入缺 transcript_path。由 lead 派工，設計在 handoff/BOOT-3-redo-pm.md。」
   - `[no-redo-dispatch]` 要保留原字樣，否則推進器會自動開 swe，而它不會讀到下方的設計。
2. 以絕對路徑指定該檔並 commit。
3. 在本單 Reply 用 `###` 標題寫結果，最後一行 `**Done：** <commit>`。

## 修正範圍（lead 裁決，派工時沿用）

產品端，由 swe 做：

- `Stop` 與 `PreToolUse` 的 hook 輸入加上 `transcript_path`，值與 `PostToolUse` 相同（`HistoryRecorder::transcript_path`）。這與 Claude Code 一致。
- 沒有會話檔時（例如 `--no-session-persistence`）省略該欄位，不填假值。
- 測試：`Stop` 與 `PreToolUse` 各檢查欄位存在、指向存在的檔案；`--no-session-persistence` 時沒有該欄位。`Stop` 觸發時，檔案要已含本回合的工具呼叫。
- `boot3_hooks.rs` 的 `a4_real_git_guard_blocks_git_stash` 改成符合內容的名稱，檔頭 A4 的說明一併更正，斷言不變。

腳本端，由 coordinator 做：`/home/ubuntu/Workspace/oh-my-moda/handoff/PROC-unexecuted-guard-ommd-format-coordinator.md`。

兩邊都完成並部署後，重做稽核第 5 項的實測，通過才改回 Done。

## Reply

### 結果（PM）

已依步驟 1 更新 backlog：BOOT-3 狀態 Done → Redo，備註開頭加 `[no-redo-dispatch]` 註記（保留原字樣，推進器不會自動開 swe），說明 lead 抽審 FAIL（docs/qa/audit/BOOT-3.md）：unexecuted-cmd-guard 在 ommd 沒有生效，因為 Stop hook 的輸入缺 transcript_path；由 lead 派工，設計在 handoff/BOOT-3-redo-pm.md。

已依步驟 2 以絕對路徑 commit 僅提交 docs/requirements/backlog.md 一檔，未 push，訊息結尾帶 Co-Authored-By trailer。

**Done：** 191b53eff
