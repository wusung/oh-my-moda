**Task ID:** SA-255
**PR:** #154 https://github.com/wusung/oh-my-moda/pull/154
**分支：** SA-255-swe-20261385
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-255-swe-20261385
**Head：** a82c886119db371ce131477750550d7142b35dae
**標題：** 啟動畫面歡迎框對齊 Claude Code (SA-255)
**開立：** task_pr.py 2026-12-15 09:17:42（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## SA-255：啟動畫面歡迎框對齊 Claude Code（REQ-249）

**Branch:** SA-255-swe-20261385　**Commit:** a82c8861

### 改動
| FR | 內容 | 位置 |
|---|---|---|
| FR-249-01 | 保留啟動前純文字 version／`Type /help for available commands.` 行（Session 行、設定 warning 由既有 stderr 輸出） | `interactive.rs` |
| FR-249-02 | 歡迎框標題 `Welcome to oh my jet!`，不含「Claude Code」（OQ-1 依 REBRAND-oh-my-jet 決策） | `welcome.rs` `PRODUCT_NAME` |
| FR-249-03 | 每列以 `console::measure_text_width` 補齊／截斷（…）到固定 58 欄，左右邊框對齊；CJK 寬字元正確；非 UTF-8 locale 退回 ASCII 框線 | `welcome.rs` |
| FR-249-04 | Suggestions 在歡迎框下方獨立區塊、附編號，只在啟動時印一次（原本每輪 prompt 前重印） | `welcome.rs`、`interactive.rs` |
| FR-249-05 | TTY：footer `⏵⏵ (shift+tab to cycle) esc to interrupt N agents` 放輸入列下一行，游標留在 prompt 後，送出後以 `\x1b[2K` 清除；stdout 非 TTY 時 footer 獨立一行在 prompt 上方；stdin 非 TTY 不輸出（FR-154-12 不變） | `render.rs` |

### 驗證
- `cargo check --workspace --tests`：CHECK_RC=0
- `cargo test --workspace --no-fail-fast`：TEST_RC=0，0 failed（含新增 `welcome::tests` 5 項、d018 PTY 測試、interactive_eof）
- `module_lint.py`：OK；`interactive_loop` 313→298，baseline 下修一起 commit
- 實測 `ommd --interactive --prompt-suggestions true`：框線六列寬度一致、建議清單在框下方

### 未含／已知限制
- NFR-249-03（UI 文字可經設定覆寫）未做：目前為常數 `PRODUCT_NAME`，留待 REBRAND 後續批次決定設定鍵。
- 預打字（prompt 出現前已輸入整行）時，`\x1b[2K` 會清到 prompt 列而非 footer 列，僅外觀影響，測試 d018c 通過。
- `--version`／`--help` 文字改名屬 REBRAND-oh-my-jet-1，本 PR 不動。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #154 23aa7bfe9b41a137b2207bd0577ccbe780640b29（pr_merge.py）
