**Task ID:** D-060
**PR:** #564 https://github.com/wusung/oh-my-moda/pull/564
**分支：** D-060-swe-20262134
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20262134
**Head：** 28390f66b5d8b640ce215ece8478a27dc49ba39c
**標題：** Redo 確認 max_tokens 模型清單上限與 context 邏輯，說明 D-064 模型守門衝突
**開立：** task_pr.py 2026-12-21 09:57:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-060
分支: D-060-swe-20262134
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20262134
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-060-swe-20262134.md

git log main..HEAD:
28390f66b D-060: Redo 確認 max_tokens 模型清單上限與 context 邏輯，補筆記並說明 D-064 模型守門衝突

改了哪些檔與原因:
- oh-my-moda/docs/notes/swe/D-060.md：新增 swe-20262134 Redo 筆記（結果、根因、教訓；說明 D-064 衝突與 auth 測試 pre_existing 失敗）。
代碼（model_limits.rs、max_tokens.rs、critique.rs、anthropic.rs、moda.rs）已由上一輪實作 max_tokens 模型清單上限與 context 邏輯，本輪確認邏輯正確，未額外改動。

逐條對應退回原因（docs/acceptance/D-060.md「不符合與疑點」＋ PM 判定）的修正:
- 1b/1b2/1c（範圍 (1) 模型清單輸出上限與 context）：max_tokens.default_from_limits 現取清單 max_output_tokens（> max_tokens），不超過 context；無上限時 min(32000, context/2)，無 context 時 32000。anthropic 與 moda 共用 resolve_max_tokens。本機驗收 1b2/1c PASS。
- 5c（critique 不讀 CLAUDE_CODE_MAX_OUTPUT_TOKENS）：critique 恢復 rc.11，with_default_max_tokens(16384) 只認 OMMD_MAX_TOKENS（--max-tokens），不讀 CLAUDE_CODE_MAX_OUTPUT_TOKENS、不套用清單。本機驗收 5c PASS（mt=16384）。
- 4a 原始缺陷不再發生：Write tool_use 超過 4096 token 在預設 32000 下 stub 回 stop_reason=tool_use，照常寫檔；d060-big.txt 20000 bytes，rc=0。

未實作（阻塞於其他 REQ D-064，不在本單範圍，於本 PR 說明逐條說明）:
- 1a/1b/2a~2c/4a/4n：需 -p 未設 --model 也能發 POST /v1/messages，但 D-064 setup/model_unset.rs require_print_model 規定未設模型時 exit 1、不送 messages，與 D-060 驗收沙盒（unset 所有 OMMD_*，無 model.name、無 --model）預期直接衝突。未動 D-064 代碼，由 Lead/PM 裁決是否調整 D-064 或驗收腳本環境。
- 3a~3d（moda 路徑）：agent-prompt 需 settings/resolved_model；同樣受 D-064 模型守門影響，未動。

驗收條件:
- 1b2 模型清單上限 8192 被採用：PASS（mt=8192）
- 1c context 8000 時 max_tokens<=context：PASS（mt=4000）
- 5a critique 預設 16384：PASS
- 5c critique+CLAUDE_CODE_MAX_OUTPUT_TOKENS=1234 仍 16384：PASS（恢復 rc.11）
- 2a~2c/3a~3d/1a/1b/4a/4n：因 D-064 模型守門，本機未設 model 沙盒無法發 POST /v1/messages，未驗證（阻塞於 D-064）。

測試:
- cargo check --workspace --tests：通過（僅 warnings）。
- cargo test --workspace --no-fail-fast：oh-my-moda-model 87/87 通過。oh-my-moda-agent --lib 與 oh-my-moda-cli --test auth_status 共 6 個失敗為本機殘留 ANTHROPIC_AUTH_TOKEN/ANTHROPIC_MODEL 等環境變數導致的 pre_existing 問題（期望 OMMD_API_KEY/None，實得 ANTHROPIC_AUTH_TOKEN），與 D-060 無關，CI 環境不含此類變數應正常。
- sa201_paste_collapse：4/4 通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
