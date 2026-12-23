**Task ID:** D-103
**PR:** #665 https://github.com/wusung/oh-my-moda/pull/665
**分支：** D-103-swe-20262282
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-103-swe-20262282
**Head：** 734a632b875e74be02a5799db7d1b3a7ba28c794
**標題：** D-103: 技能清單送入模型請求（2/2）
**開立：** task_pr.py 2026-12-23 07:16:28（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
模型現在會在系統提示中看到可用技能的名稱與描述，能自行以 `Skill` 工具載入。這是 REQ-291 的第 2 張，與已合入的 #612 須同版出貨。

## 改動
- 新模組 `agent/src/skill_listing/`：產生清單、跳脫外部文字、套用單筆與總量上限。
- 清單放在系統提示中 AGENTS.md 之後、環境資訊之前。該次請求的工具表沒有 `Skill` 時不送清單，主 agent 與 subagent 用同一個判斷。
- 新設定 `skillListingMaxDescChars`、`skillListingBudgetFraction`，以及環境變數 `SLASH_COMMAND_TOOL_CHAR_BUDGET`。無效值會警告並改用預設值。
- `Model` trait 新增 `context_window()`，共用既有的模型清單快取，用來換算總量上限。
- `docs/usage.md` 新增說明。

## 審查重點
- 技能在會話中有變動時，下一輪會重新產生清單；沒有變動時重用同一字串，不影響提示快取。
- 只有在有技能且使用者自行設定 `max_tokens` 時，才會比以前多一次 `GET /v1/models`。

## 測試
- 新增 `tests/d103_skill_listing.rs` 14 項：修正前全失敗，修正後全過。`d103_skill_tool` 15 項未修改、全過。
- 非 CLI 各 crate：1373 passed、0 failed。
- CLI：1084 passed、1 failed。失敗的是已知偶發的 `ac2_ac3_busy_layout_and_typing`，單獨重跑兩次都通過。
- 沒有技能時，修正前後的請求逐位元相同（以 `--bare` 比對）。
- `module_lint.py --base main`：OK。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #665 ed617c01c9ecbe730f3228f1cdf3c74db82703b8（pr_merge.py）
