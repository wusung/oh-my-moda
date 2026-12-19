**Task ID:** SA-099
**PR:** #419 https://github.com/wusung/oh-my-moda/pull/419
**分支：** SA-099-swe-20261880
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-099-swe-20261880
**Head：** 85154ddd063f34fc31c84309bdd693b3fe03bb70
**標題：** Redo /context 窄終端（COLUMNS=60）降級為列表
**開立：** task_pr.py 2026-12-20 02:55:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-099（Redo：驗收 FAIL AC-080-05）
**Branch:** SA-099-swe-20261880
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-099-swe-20261880
**Handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-099-swe-20261880.md
**REQ:** docs/requirements/sa/REQ-080-context-command.md（NFR-080-03、AC-080-05）

## Commits（git log --oneline main..HEAD）
```
85154ddd0 SA-099: Redo /context 窄終端降級列表（COLUMNS 生效、網格寬 62 門檻、列表依顯示寬度換行）
```

## 退回原因與修正（逐條）
退回：docs/acceptance/SA-099.md AC-080-05 ❌「寬度 60 欄時仍輸出 box-drawing 網格，未降級為列表，行超過 60 欄會被截斷」。

| 根因 | 修正（crates/oh-my-moda-agent/src/context_command.rs） |
|---|---|
| `term_width()` 用 `console::Term::stdout().size()`：非 TTY 固定回 79、不讀 `COLUMNS`，`COLUMNS=60 ommd context all > file` 永遠走網格 | 新增純函式 `resolve_width(COLUMNS, tty)`：優先 `COLUMNS`（明示覆寫）→ TTY 實寬（`size_checked`）→ 預設 80 |
| 網格實寬 62 欄，門檻 `width <= 60`，61 欄仍輸出網格而截斷 | 門檻改 `width < GRID_WIDTH(62)` |
| 列表模式「建議」行含 CJK，顯示寬度 > 60，終端強制斷行 | 建議改獨立縮排行，`push_wrapped` 依顯示寬度（CJK 2 欄、不計 ANSI）換行，優先在空白處斷行 |

## 測試
- `cargo check --workspace --tests`：0 errors
- `cargo test --workspace --no-fail-fast`：passed 1254, failed 0
  - 註：`tool::todo::tests::*` 在並行下偶發失敗（session store 共用狀態），與本改動無關；單執行緒 309/309 通過、最終整輪 0 失敗。
- 新增單元測試：`columns_env_overrides_non_tty_default`、`list_lines_fit_sixty_cols`（每行顯示寬度 ≤ 60、不切斷英文單字）；`render_context_sixty_cols_degrades_to_list` 改為 60／61 列表、62 網格。
- `module_lint --base main`：MODULE-LINT OK 324
- 黑箱（test 建出的 ommd，沙盒 HOME）：`COLUMNS=60 timeout 60 ommd context all </dev/null > out.txt` → 列表、無 ╔║╚、最大行寬 47；未設 COLUMNS（非 TTY 預設 80）→ 網格。

## 驗收條件
- AC-080-05：`COLUMNS=60 ommd context all` 輸出列表形式、每行 ≤ 60 欄、不斷行錯亂 → 本 PR 修正。
- AC-080-01／02／04：上輪已 ✅，計算邏輯未改。
- AC-080-03：⏭ SKIP（需模擬端點注入 >100% usage，CLI 層無法 mock；PM 判定非缺陷），本輪不實作。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #419 3acaad5e676a09b5566db9c5e19633b482e7b81b（pr_merge.py）
