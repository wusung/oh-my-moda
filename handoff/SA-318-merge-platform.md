**Task ID:** SA-318
**PR:** #1080 https://github.com/wusung/oh-my-moda/pull/1080
**分支：** SA-318-swe-20262752
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-318-swe-20262752
**Head：** e599f5ab8106f25b5bcc3dbdbf7d643c73d1040f
**標題：** -p 展開技能與自訂命令
**開立：** task_pr.py 2026-12-31 15:01:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-318
**分支:** SA-318-swe-20262752

第 3 批（REQ-296 FR-296-04、AC-296-06、AC-296-10）。

## 問題

`ommd -p "/<技能或自訂命令>"` 把原文送給模型，技能內容沒有送出；互動模式則會展開。

## 改動

- `-p`（含 `--input-format stream-json` 的每則訊息與代理的 `initialPrompt`）展開開頭的技能與自訂命令後送出，與互動模式共用同一份展開程式。
- `UserPromptSubmit` hook 收到原文；被擋下時不執行內嵌命令。
- 內嵌命令沒有獲准或執行失敗時不送出，結束碼 1。
- `user-invocable: false` 的技能只印說明，不送模型，結束碼 0。
- `--disable-slash-commands`、`--safe-mode` 時照舊送原文。

**不相容變更：** 開頭的技能或自訂命令以前是原文送給模型，現在展開後送出。

## 測試

Commit `e599f5ab8`：

- oh-my-moda-cli `sa318_`：38 項通過（run 52918487102）
- oh-my-moda-agent `--lib`：1627 項通過（run 52918749896）
- oh-my-moda-cli `sa331_`：12 項通過（run 52919036612）
- oh-my-moda-cli `sa346_prompt`：37 項通過（run 52919279777）
- oh-my-moda-cli `sa031_`：27 項通過（run 52919567286）
- oh-my-moda-cli `sa035_`：55 項通過（run 52919803867）

既有測試只改 `sa318_print_unavailable.rs` 的 `unsupported_names_yield_to_user_definitions`：同名自訂的 `/memory`、`/init` 由「送原文」改為「送展開後的內容」。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1080 cde31137092377a20b1a85a9d1f7c55504e6fb26（pr_merge.py）
