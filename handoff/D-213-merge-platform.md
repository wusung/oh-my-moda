**Task ID:** D-213
**PR:** #722 https://github.com/wusung/oh-my-moda/pull/722
**分支：** D-213-swe-20262334
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-213-swe-20262334
**Head：** 14ab2fe471b13e9b9a2d00eeaf4b616a42d27ba0
**標題：** D-213: 互動模式的回覆轉換 markdown 樣式
**開立：** task_pr.py 2026-12-23 20:39:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
互動模式的助手回覆原本把 `**`、反引號、`#`、`|---|` 原樣印出，現在轉成終端樣式與表格（REQ-315 FR-315-06），並新增集中定義的顏色模組（FR-315-01）。

- **Task ID：** D-213
- **分支：** D-213-swe-20262334
- **worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-213-swe-20262334
- **交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-213-swe-20262341.md（前一輪：D-213-swe-20262334.md）

```
14ab2fe47 D-213: 修正跳脫反引號造成的 panic 與表格儲存格的 Tab
5141f4f0a Merge branch 'main' into D-213-swe-20262334
360537ec0 Merge branch 'main' into D-213-swe-20262334
03e5fde33 D-213: 互動模式的回覆轉換 markdown 樣式與表格
```

## 本次修正（`14ab2fe47`，回應 head 360537ec0 的 review FAIL）
- **panic**：反斜線後接兩個以上反引號時，第一個被跳脫，剩下的長度沒有登記過，`inline.rs` 的 `&self.ticks[&len]` 因此 panic。改用 `get()`，查無時原樣輸出剩餘的反引號。
- **表格儲存格的 Tab**：比照段落先換成四個空白，框線才會對齊。
- **測試**：新增 `src/markdown/tests/hostile.rs`，修正前 5 項全部失敗。
  - 反斜線後接 2、3、4 個反引號，其後另有相同與不同長度的反引號串，以及位在標題、清單、引用、儲存格內。
  - 16 個 ASCII 符號長度 1～4 的所有組合；長度 1～3 的組合另放進標題、清單、引用、儲存格。
  - 固定種子的隨機短文字 15,000 組，含中文、寬字元、組合字元與控制字元，寬度 0～100。
  - 列舉與隨機測試都比對「逐位元組送入」與「一次送入」的結果。
- `markdown/` 內其餘索引、切片與減法已逐一檢查，沒有發現其他會 panic 的地方。

## 整體改動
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
- 分段一致性、不漏字、折行、效能：`src/markdown/tests.rs`；任意輸入不 panic：`src/markdown/tests/hostile.rs`。
- 本機：`cargo check --workspace --tests` 通過，`MODULE-LINT OK`。完整 workspace 測試因單次執行時間上限而分次執行，涵蓋全部 234 個測試執行檔：3373 通過、1 失敗、4 略過。
- 失敗的是 `approval_prompt::file_change::tests::replacing_five_thousand_lines_takes_less_than_a_second`（上限 1 秒，實測 1.07 秒，當時本機負載約 50）。本 PR 沒有改到該模組，單獨重跑 3 次都通過。

## 審查時請注意
- `tests/d181_terminal_text.rs` 有三項互動模式的斷言改為後續列縮排兩格（FR-315-06）；移除控制字元的檢查不變。
- 效能測試的 2 秒上限只在最佳化建置套用，debug 建置放寬為 15 秒。只對 cli crate 開最佳化時，1 MB 回覆約 0.35 秒。
- 程式碼區塊的長列不折行，由終端自動換行，複製時才是完整的一行。
- 巢狀編號、清單後的引用、表格最小欄寬、`www.`、`&nbsp;`、強調色 174 等與 Claude Code 的差異由 D-224 處理，不在本 PR。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #722 51dbeeba935ef584259ae446a214660d8e616bc6（pr_merge.py）
