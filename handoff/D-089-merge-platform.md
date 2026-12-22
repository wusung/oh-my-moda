**Task ID:** D-089
**PR:** #586 https://github.com/wusung/oh-my-moda/pull/586
**分支：** D-089-swe-20262170
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-089-swe-20262170
**Head：** f076b47c3f9e6b919ac47549d30e6ff522d6a0b3
**標題：** 模型層解析 thinking block，續回合回送並輸出到 stream-json
**開立：** task_pr.py 2026-12-22 07:04:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-089：模型層解析 thinking block

**做法**
- 新檔 `oh-my-moda-model/src/thinking.rs`：`ThinkingBlock::{Thinking{thinking,signature}, Redacted{data}}` 型別、解析、請求參數、回送。
- `Generation.thinking`、`GenerationChunk.thinking`、`HistoryEntry::Assistant.thinking`（serde default，舊 transcript 可讀）。
- 解析：anthropic SSE（thinking／redacted_thinking／thinking_delta／signature_delta）、JSON 本體、moda `reasoning_content`／`reasoning`。
- 請求：`MAX_THINKING_TOKENS` 有值，或 settings `alwaysThinkingEnabled: true`（預算 31999）時帶 `thinking:{type:"enabled",budget_tokens}`；`MAX_THINKING_TOKENS=0` 關閉；皆未設不送。預算夾在 1024～max_tokens-1，調整時於 `OMMD_DEBUG` 輸出。
- 續回合與 `--continue`：thinking（含 signature、redacted 原樣）放在 text／tool_use 之前回送；沒有 signature 的不回送，也不送到 moda 端點。
- stream-json 與 `--forward-subagent-text` 輸出 thinking block。

**審查請留意**
- 進行中的 tool 回合若以沒有 thinking 的 assistant 訊息開頭（舊 transcript、中途開啟），該次請求不帶 `thinking` 參數，避免 API 回 400。
- 收到 thinking 後才 overloaded 視為已開始輸出，不重試（與 text／tool_use 一致）。
- `Generation` 沒有區塊交錯順序資訊，輸出與回送一律 thinking 在前。
- 既有測試檔的改動只有 struct literal 補 `thinking` 欄位。
- 未對真實端點實測，驗證皆為 stub。

**驗證（worktree 本機）**
- `cargo check --workspace --tests`：rc=0。
- `cargo test --no-fail-fast` 分兩組並行、合起來涵蓋整個 workspace：`-p oh-my-moda-cli` 845 passed／0 failed／1 ignored；`--workspace --exclude oh-my-moda-cli` 1131 passed／0 failed。
- `module_lint.py`：OK；`loop_.rs` 1175 → 1174（基準已下修），`translate_prompt` 行數不變。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #586 17ecaa978c12c2283b827042450563cde793c1c7（pr_merge.py）
