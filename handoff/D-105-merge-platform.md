**Task ID:** D-105
**PR:** #809 https://github.com/wusung/oh-my-moda/pull/809
**分支：** D-105-swe-20262415
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-105-swe-20262415
**Head：** 48b72ba8ca7071c9cd7d0b1002a080dbfc69454c
**標題：** Redo a20: 工具續回合保留無簽章 thinking
**開立：** task_pr.py 2026-12-25 04:07:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-105（Redo，僅 a20）
**分支：** D-105-swe-20262415
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-105-swe-20262415
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-105-redo-a20-lead.md（lead）；/home/ubuntu/Workspace/oh-my-moda/handoff/D-105-swe-20262415.md（推進器）
**Commits：** `git log --oneline main..HEAD` → 48b72ba8c

## 退回原因（逐條對應）
- **AC-180-20**（`docs/requirements/sa/REQ-180-auto-mode-classifier-model.md` 第 151 行）：「主對話請求有 `thinking`」。驗收檔 `docs/acceptance/D-105.md` 的 a20：第二次請求（帶 tool_result）`main_thinking=[True, False]`。
- **根因**：第一次回應的 thinking 無 signature，`thinking::attach` 只回送有簽章的 block，續回合 assistant 訊息不以 thinking 開頭，`tool_turn_lacks_thinking` 因此停用 thinking。
- **修正**：`attach` 改為回送非空白的 thinking（空白 block 仍不回送）。續回合主對話請求帶 `thinking`。分類器請求仍 `without_thinking`，未改。

## 行為變更
- 端點自行產生的無簽章 thinking 現在會在工具續回合原樣回送（先前被丟棄）。
- 真實 Anthropic 端點不回傳無簽章 thinking，此路徑只影響會回傳無簽章 thinking 的端點。
- 本 PR 未在真實端點驗證無簽章 replay 的相容性；需 qa 於 rc 上做真實模型量測確認。

## 測試
- 先寫測試並確認失敗：`unsigned_thinking_is_replayed_so_tool_continuation_keeps_thinking`、`non_blank_thinking_and_redacted_blocks_are_replayed` 皆 FAILED。
- 修正後：`cargo test -p oh-my-moda-model thinking` 全數 ok（含新測試）。
- `cargo check --workspace --tests`：Finished。
- `cargo test --workspace --no-fail-fast`：唯一失敗 `d242_key_endpoint::request_paths::remote_control`（remote control 握手讀到 HTTP 200，疑為埠衝突，與本變更無關）；單獨重跑 `cargo test -p oh-my-moda-cli --test d242_key_endpoint remote_control` 為 ok。其餘套件全數通過。
- `scripts/py/module_lint.py`：MODULE-LINT OK 1027。

## 未做（範圍外）
- stub 端到端測試（記錄兩次主對話請求）未加；改以 `translate_prompt` → `apply_budget` 的單元測試覆蓋同一條路徑。
- `live_turn.rs` 的 session 歷史持久化仍只保存有簽章的 thinking（D-089），本單未改。
- AC-180-11～16、18～21 的斷言未改。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #809 ab15b176287e79701cdbd2c0a4c8dcea6b3b294e（pr_merge.py）
