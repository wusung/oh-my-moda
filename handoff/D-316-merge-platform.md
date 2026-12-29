**Task ID:** D-316
**PR:** #960 https://github.com/wusung/oh-my-moda/pull/960
**分支：** D-316-swe-20262599
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-316-swe-20262599
**Head：** 9dcd56260b247c631246b1bf7ed4b18953469e9a
**標題：** D-316: --no-session-persistence 的互動會話保留對話
**開立：** task_pr.py 2026-12-29 12:02:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-316：`--no-session-persistence` 的互動會話保留對話（v0.12.0）

## 變更
- `HistoryRecorder::in_memory()`：`file_ok = false`、無 `record_keeper`、不建立目錄；寫檔依 `file_ok` 略過，`transcript_path()` 回 `None`。
- `attach_history` 在 `session == None` 時掛載記憶體紀錄器，互動啟動、`-p`、`/clear` 皆走此路徑；會話檔建立失敗（continuing without persistence）同受益。
- 摘要文字在 `transcript_path()` 為 `None` 時不列檔案路徑。
- 新增整合測試 `crates/oh-my-moda-cli/tests/it/d316_no_persistence_memory.rs`（`d316_` 前綴，登記於 `tests/it/main.rs`）與 `HistoryRecorder` 單元測試。

## 驗收（AC 7，全部通過）
1. 兩回合互動順序正確，含工具呼叫與結果。
2. `/clear` 清除前後皆有對照；清除後不含先前內容。
3. 全程會話目錄無新檔；`--continue` 找不到這段對話；一般會話同目錄有檔案作對照。
4. `/compact`、`/copy`、`/context` 皆用記憶體對話。
5. 自動壓縮（互動與 `-p` 單一回合多次工具呼叫）各送出一次摘要請求；未達門檻對照無。
6. Esc 中斷後下一個請求每個工具呼叫都有結果；一般會話對照同樣。
7. 一般會話請求與檔案內容不變；`d124_`、`d217_`、`d243_`、`resume`、`session_no_persistence`、`sa347_`、`agent --lib history/compact` 不退步。

## 文件
- `docs/usage.md`：新增 `--no-session-persistence` 說明（v0.12.0 起），刪除「不會自動壓縮」已知限制。
- `docs/notes/swe/D-316.md`、`docs/notes/swe/SA-347.md`：同步更新。

module_lint OK；所有 commit 以 `D-316:` 開頭、結尾 `Co-Authored-By: Claude Haiku 5.5 <noreply@anthropic.com>`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #960 64899928878ab819f5dc10a03ca11d73de0e84f6（pr_merge.py）
