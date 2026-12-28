**Task ID:** D-104
**PR:** #941 https://github.com/wusung/oh-my-moda/pull/941
**分支：** D-104-swe-20262538
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-104-swe-20262538
**Head：** e28d2317c736de1efa39caafcfc17e32fc04ed9c
**標題：** auto-mode 內建規則改為 CC 的 label 格式與類別
**開立：** task_pr.py 2026-12-29 04:40:34（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要
- `ommd auto-mode defaults`／`config` 的內建規則改為 Claude Code 格式 `<Label>: <說明>`；environment 為 `**<鍵>**: <值>`，未設定寫 `None configured`。
- label 名稱與四類別順序沿用 Claude Code：environment 21、allow 16（補 `Memory Directory`）、soft_deny 72、hard_deny 1。
- 說明文字由 ommd 自行撰寫，未複製 Claude Code 原文；不含 Claude Code 工具名稱。
- 測試移至 `auto_mode/defaults/tests.rs`，比對各類別 label 清單（順序相同）且不重複。
- 既有測試 `commands/auto_mode/tests.rs` 的 `--label git` 斷言改為命中新規則（斷言更明確，未刪除）。
- 文件：`docs/usage.md` 寫明 v0.12.0 起的格式；`docs/notes/swe/D-104.md`。

## 不變更
`--label` 比對（D-099）、`$defaults` 展開與規則合併（D-192）、分類器（D-119）。

## 測試（quick_test，GitHub Actions）
- `check` oh-my-moda-config／oh-my-moda-agent／oh-my-moda-cli：QUICK PASS
- `test oh-my-moda-config --lib auto_mode`：12 passed, 0 failed
- `test oh-my-moda-cli auto_mode`：41 passed, 0 failed
- `test oh-my-moda-cli d192_`：21 passed, 0 failed
- `module_lint.py`：MODULE-LINT OK 1136；基準未調高

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #941 f0c7fcbce16db9df3309b9b9bc6d6ace216e98d1（pr_merge.py）
