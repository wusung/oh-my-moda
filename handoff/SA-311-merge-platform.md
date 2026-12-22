**Task ID:** SA-311
**PR:** #627 https://github.com/wusung/oh-my-moda/pull/627
**分支：** SA-311-swe-20262233
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-311-swe-20262233
**Head：** c3b386ea45bf8823046235bb229a03ff531fbc69
**標題：** SA-311: hook 支援 onFailure，設為 block 時失敗即阻擋
**開立：** task_pr.py 2026-12-22 23:27:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
PreToolUse hook 可設 `"onFailure": "block"`，讓把關用的 hook 在壞掉或逾時時阻擋工具呼叫。需求：REQ-145（FR-145-01～09）。D-075 已把 hook 失敗改為放行，本 PR 須與它在同一個 rc 出版。

## 行為變更

- 設 `"block"` 的 PreToolUse hook 失敗時不執行工具，並回覆模型 `PreToolUse:<工具> hook error: [<command>]: failed; blocking because onFailure is "block"`，下一行起是原因；逾時顯示 `timed out`。`-p` 的結束碼仍為 0。
- 未設或設 `"continue"` 時維持 D-075 的放行。exit 2 不受此欄位影響，照樣阻擋。
- `onFailure` 為其他值時，該 hook 不載入並印警告（檔案、欄位路徑、允許值）。若是 PreToolUse hook 且同檔有 `permissions`，該檔的 `permissions` 不套用並標記 fail-closed：需要權限的呼叫一律拒絕，互動模式改為逐次詢問。過去這個欄位會被靜默忽略。
- `Stop`、`Interrupt` 不受影響。

## 審查重點

- `settings/hook_on_failure.rs`：非法值在逐檔解析時、合併之前處理。只刪除 `permissions` 會讓 deny 規則消失，所以同時走既有的 fail-closed 流程。
- 同檔沒有 `permissions` 時不標記 fail-closed，避免停用其他設定檔的規則。
- `loop_/pre_tool_hook.rs`：`onFailure` 阻擋時不加 `Hook denied tool <名稱>: ` 前綴，以符合 AC-145-01；其他拒絕訊息不變。

## 測試

- `cargo check --workspace --tests`：exit 0
- `cargo test --workspace --no-fail-fast`：2116 passed、0 failed、1 ignored
- `module_lint.py`：`MODULE-LINT OK 542`
- 新增端到端測試 11 個（含 PTY 互動模式），涵蓋 AC-145-01～09；修正前其中 5 個失敗。另有 config 8 個、hooks 8 個單元測試。

## 不在本 PR

防護 hook 加上 `"onFailure": "block"`（FR-145-10）由 coordinator 另行處理，須在 v0.11.0 出版前完成。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #627 6f33dcb113b2dbc7fdffce7471e9eb017244366b（pr_merge.py）
