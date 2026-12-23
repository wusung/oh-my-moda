**Task ID:** D-213
**PR:** #722 https://github.com/wusung/oh-my-moda/pull/722
**分支：** D-213-swe-20262334
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-213-swe-20262334
**Head：** 360537ec0a295e87d5eff71843cf6c3b7a589c43
**標題：** D-213: 互動模式的回覆轉換 markdown 樣式
**開立：** task_pr.py 2026-12-23 18:59:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
互動模式的助手回覆原本把 `**`、反引號、`#`、`|---|` 原樣印出，現在轉成終端樣式與表格（REQ-315 FR-315-06），並新增集中定義的顏色模組（FR-315-01）。

- **Task ID：** D-213
- **分支：** D-213-swe-20262334
- **worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-213-swe-20262334
- **交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-213-swe-20262334.md

```
360537ec0 Merge branch 'main' into D-213-swe-20262334
03e5fde33 D-213: 互動模式的回覆轉換 markdown 樣式與表格
```

## 改動
- `oh-my-moda-ui/src/theme.rs`：FR-315-01 色表、色彩能力判定，以及唯一產生 SGR 的地方。
- `oh-my-moda-cli/src/markdown.rs`、`markdown/`：可分段送入的轉換器。先移除控制字元再逐行解析，因此切段方式不影響結果；D-214 會沿用。
- `oh-my-moda-cli/src/render.rs`：`assistant_block()` 改用轉換器。
- `oh-my-moda-agent/src/tool_render.rs`、`cli/src/bottom_bar.rs`：工具呼叫前的中間文字是另一個出口，以註冊函式共用同一轉換。
- `oh-my-moda-agent` 的 `prompt_text::width()` 改為公開，`TerminalFilter` 加上 `Clone`。
- `oh-my-moda-cli/Cargo.toml`：直接相依 `unicode-width` 0.2（`console` 已帶入的版本）。
- `docs/usage.md`、`docs/notes/swe/D-213.md`。

`-p`、`--output-format`、會話紀錄、`/copy` 與送給模型的內容仍是原始 markdown。

## 驗收
- AC-315-06～09：`tests/d213_markdown.rs`，以 pty 執行並還原畫面，不需要 tmux。
- 分段一致性、不漏字、折行、效能：`src/markdown/tests.rs`。
- 本機：`cargo check --workspace --tests` 通過；ui 與 cli crate 的測試全部通過；`MODULE-LINT OK`。其餘 crate 的測試由 CI 執行。

## 審查時請注意
- `tests/d181_terminal_text.rs` 有三項互動模式的斷言改為後續列縮排兩格（FR-315-06）；移除控制字元的檢查不變。
- 效能測試的 2 秒上限只在最佳化建置套用，debug 建置放寬為 15 秒。只對 cli crate 開最佳化時，1 MB 回覆約 0.35 秒。
- 程式碼區塊的長列不折行，由終端自動換行，複製時才是完整的一行。
- 與 Claude Code 的其他差異列在交接單 Reply。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
