**Task ID:** D-044
**PR:** #449 https://github.com/wusung/oh-my-moda/pull/449
**分支：** D-044-swe-20261911
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-044-swe-20261911
**Head：** 103cd7a437898460f6c6ca194c18cfb5b4b373e4
**標題：** D-044: autoMode 規則改字串陣列（CC 格式），舊格式相容
**開立：** task_pr.py 2026-12-20 06:43:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-044：settings `autoMode` 規則改為 Claude Code 格式（自然語言字串陣列）

- Task ID：D-044（defect，Medium，v0.9.0 線）
- 分支：`D-044-swe-20261911`
- worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-044-swe-20261911
- 交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-044-swe-20261911.md

### git log --oneline main..HEAD
```
103cd7a43 D-044: autoMode 規則改字串陣列（對標 Claude Code），舊 struct 相容讀入
```

### 改動檔與原因
- `crates/oh-my-moda-config/src/auto_mode.rs`：分類改為 `Vec<AutoModeEntry>`；新增 `parse_section` 逐元素寬鬆解析（壞元素只略過並警告 `autoMode.<分類>[<索引>]`，其餘規則照常生效）；內建預設改成字串規則。
- `crates/oh-my-moda-config/src/auto_mode/entry.rs`（新）：`#[serde(untagged)] AutoModeEntry { Text(String), Legacy(AutoModeRule) }`、`as_text()`；序列化一律輸出字串（Legacy 只讀不寫）。
- `crates/oh-my-moda-config/src/settings.rs`：`section!("autoMode")` 換成同一行的 `parse_section` 呼叫（行數維持基準 1520）；re-export `AutoModeEntry`。
- `crates/oh-my-moda-cli/src/commands/auto_mode/{mod.rs,defaults.rs}`：`--label` 改成不分大小寫的子字串比對規則字串（舊格式字串以 label 開頭，原本前綴比對的結果仍命中）。
- 測試：`crates/oh-my-moda-config/tests/auto_mode_settings.rs`（新，(a) 字串無警告、(b) 舊格式轉字串、(c) 壞元素只略過、(d) 預設為字串陣列）、`config/src/auto_mode/tests.rs`（新）、`cli/src/commands/auto_mode/tests.rs`（改成字串規則）。

### 測試與實測證據
- 修改前：`cargo test -p oh-my-moda-config --test auto_mode_settings` → `0 passed; 4 failed`；修改後 4/4 ok。
- `cargo check --workspace --tests` → Finished（無 error）。
- `cargo test --workspace --no-fail-fast`：只有 `oh-my-moda-agent --lib` 的 `tool::todo::tests::mark_complete_unknown_id_errors` 失敗。這是既有的並行競態：agent crate 本分支沒有改動，`--test-threads=1` 連跑 2 次都是 6/6 ok。其餘全部 ok。
- `module_lint.py` → `MODULE-LINT OK 355`。
- 實測（HOME 隔離）：settings `{"autoMode":{"environment":["Trusted repo: github.com/acme"],"soft_deny":["Never push to main"]}}` → `ommd auto-mode config` 列出兩條字串規則，沒有 `invalid type` 警告；舊格式＋壞元素 `42` → `["bash:ls（tool=bash, pattern=ls *）","Read files"]`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #449 368586855bd181b3359d9b7d0483f8bdb01c30c0（pr_merge.py）
