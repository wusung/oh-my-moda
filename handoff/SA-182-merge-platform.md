**Task ID:** SA-182
**PR:** #1024 https://github.com/wusung/oh-my-moda/pull/1024
**分支：** SA-182-swe-20262675
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-swe-20262675
**Head：** a4477fe7e22b6272861632e944dfd0c3841034ef
**標題：** 支援 .claude/rules 規則檔
**開立：** task_pr.py 2026-12-30 09:40:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-182 第 1 批，REQ-182）

ommd 現在讀取 `.claude/rules/` 的規則檔。以前只讀五個固定位置的指示檔，大型專案的指示只能放在同一份檔案。

- 沒有 `paths` 的規則在啟動時載入，接在指示檔之後，先使用者層、再專案層。
- 有 `paths` 的規則等模型用 Read、Write、Edit 處理符合的檔案時才送出，每段對話一次；壓縮後可再次送出，恢復會話時不重複。
- 規則檔可以用 `@路徑` 匯入其他檔案（REQ-312 AC-312-07）。
- `--setting-sources` 沒有列出的層不載入；`--bare` 與 `--safe-mode` 都不載入。
- `--debug=rules` 記錄每個規則的處理結果，不含內容。

涵蓋 FR-182-01～03、05～09、11～13，以及 FR-182-04 的 Read、Write、Edit。

## 安全

- 專案規則的符號連結（含連結目錄）解析後必須在專案內，或由使用者層、managed 的 `trustedExternalRules` 核准；帶 `paths` 的專案外規則一律不載入。網路路徑不跟隨。
- `-p` 在未受信任的資料夾照常載入專案規則，與 `AGENTS.md` 及 Claude Code 2.1.358 相同。

## 與規格或 Claude Code 不同之處

- **使用者層的外部連結**：FR-182-08 要求核准；實測 Claude Code 直接載入，包括帶 `paths` 的規則，這裡照 Claude Code。
- **`paths: [unclosed`**：AC-182-08 要求改在啟動時載入；實測 Claude Code 把單行的值當成文字，規則不載入，這裡照 Claude Code。清單項目的 YAML 錯誤仍在啟動時載入。

## 行為變更（需列入 v0.12.0 changelog）

- 已有 `.claude/rules/` 的專案，規則會開始送給模型，token 用量因此增加。

## 留給第 2 批

- Bash 讀取檔案時觸發（FR-182-04 的命令列舉、AC-182-05）。
- `claudeMdExcludes`（AC-182-10）。
- `--add-dir` 搭配 `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1`（AC-182-14）。

## 測試（GitHub Actions）

- 單元測試：樣式比對、大括號與預算、frontmatter、連結、重複、匯入。
- 端到端 `sa182_`：AC-182-01～04、09、11、12，以及未信任資料夾與 debug 記錄。AC-182-06、07、13 由單元測試涵蓋。
- 併入 main（含 SA-322）後，在 commit `a4477fe7e` 上重跑：config 單元 1168 項與整合 127 項、agent 單元 1341 項與整合 291 項、cli 單元 253 項全過。
- cli 整合：2907 項通過、1 項失敗，失敗的是 `d252_resize::output_from_another_thread_right_after_a_resize`（縮放視窗時 MCP 事件印出後有殘字）。本 PR 沒有改終端機程式；同一 commit 重跑 `d252_` 三次都通過（各 9 項），已另行登錄為既有缺陷。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1024 bcb92f32077cc5af2fd88c23eb61729673ddc7a9（pr_merge.py）
