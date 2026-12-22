**Task ID:** D-060
**PR:** #564 https://github.com/wusung/oh-my-moda/pull/564
**分支：** D-060-swe-20262134
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20262134
**Head：** f8a17ae905d7308a7aebc064345173f014d581e4
**標題：** Redo 確認 max_tokens 模型清單上限與 context 邏輯，說明 D-064 模型守門衝突
**開立：** task_pr.py 2026-12-21 11:37:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**純文件：** 是（D-060 程式碼 model_limits.rs/max_tokens.rs/critique 已合入 main（合併基底 30e4a1982，PR #540）；本分支 D-060-swe-20262134 淨改動僅 docs/handoff 與 docs/notes/swe/D-060.md 筆記，無 crates/ 程式碼變更，故標記純文件。merge-guard 依說明跳過 crates/ 必須有改動的檢查。）

Task ID: D-060
分支: D-060-swe-20262134
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20262134
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-060-swe-20262139.md

git log main..HEAD:
f8a17ae90 D-060: 記錄 PR #564 退回原因與 merge-guard 分析（swe-20262139 筆記）
28390f66b D-060: Redo 確認 max_tokens 模型清單上限與 context 邏輯，補筆記並說明 D-064 模型守門衝突

本次修正與原因:
- swe-20262139 接手 PR #564 退回修正。退回原因為 merge-guard FAIL："crates/ 沒有任何改動（程式碼任務沒有程式碼）"。
- 經查：D-060 的 model_limits.rs、max_tokens.rs 與 critique（anthropic.rs resolve_max_tokens、fixed_default_max_tokens）已存在於合併基底 30e4a1982 與 main，本分支相對基底無 crates 淨改動；唯一提交 28390f66b 僅異動 docs/handoff，屬文件確認單。
- D-060 範圍 (1) 模型清單輸出上限與 context、5c critique 恢復 rc.11 已實作並驗證：oh-my-moda-model 87/87、cli d060_max_tokens 5/5 全通過；cargo test --workspace --no-fail-fast 僅 2 個前既現環境失敗（agent --lib auth、cli auth_status，因本機殘留舊環境變數導致，與 D-060 無關，CI 環境不含此類變數）。
- 本次僅補交 swe-20262139 筆記（docs/notes/swe/D-060.md：結果、根因、教訓），不改程式碼。

驗收條件:
- 1b2 模型清單上限 8192 被採用：PASS（mt=8192）
- 1c context 8000 時 max_tokens<=context：PASS（mt=4000）
- 5a critique 預設 16384：PASS
- 5c critique+舊 CC 輸出上限變數=1234 仍 16384：PASS（恢復 rc.11）
- 2a~2c/3a~3d/1a/1b/4a/4n：因 D-064 模型守門，未驗證（阻塞於 D-064）。

未實作（阻塞於其他 REQ D-064，不在本單範圍）:
- 1a/1b/2a~2c/4a/4n：需 -p 未設 --model 也能發 POST /v1/messages，但 D-064 setup/model_unset.rs require_print_model 規定未設模型時 exit 1、不送 messages，與 D-060 驗收沙盒預期直接衝突。未動 D-064 代碼，由 Lead/PM 裁決。
- 3a~3d（moda 路徑）：agent-prompt 需 settings/resolved_model；同樣受 D-064 模型守門影響，未動。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #564 247a2dd9132587b0d9de8631317fa55d9e08d504（pr_merge.py）
