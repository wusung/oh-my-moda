**Task ID:** SA-095
**PR:** #273 https://github.com/wusung/oh-my-moda/pull/273
**分支：** SA-095-swe-20261602
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-095-swe-20261602
**Head：** bf221e53fe8020d182c600f8bcc03a8d7c1f6c65
**標題：** SA-095: implement output style (/output-style command)
**開立：** task_pr.py 2026-12-17 17:52:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-095 Output style (/output-style command)

實作內容：
- 新增 `crates/oh-my-moda-config/src/output_style.rs` 與 `output_style/tests.rs`：OutputStyleSet / OutputStyle / OutputStyleSource，載入內建 (Default/Proactive/Concise/Explanatory/Learning) 與專案/使用者/managed/plugin 目錄的 *.md 風格檔，支援 frontmatter (name/description/keep-coding-instructions/force-for-plugin)、未知欄位靜默忽略、YAML 解析失敗以檔名載入不中斷
- `settings.rs` 新增 `output_style` 欄位 (outputStyle)，優先讀取 `.claude/settings.local.json`
- `agent.rs` 注入選中風格的系統提示片段（非 Default 時），透過 `output_style_system_part()` 輔助函式使 `run` 保持 ≤100 行基準
- `slash_commands.rs` 新增 `/output-style` 斜線命令切換並持久化至 `.claude/settings.local.json`

驗證：
- cargo check --workspace --tests: EXIT=0
- cargo test --workspace --no-fail-fast: EXIT=0
- module_lint --report: EXIT=0 (MODULE-LINT OK 215)

Commit: bf221e53
