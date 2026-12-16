**Task ID:** SA-250
**PR:** #225 https://github.com/wusung/oh-my-moda/pull/225
**分支：** SA-250-swe-20261520
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-250-swe-20261520
**Head：** a87248927ccdaa189452939fbb0e56555049ae41
**標題：** Redo 子代理 system prompt 明確標示子代理身份
**開立：** task_pr.py 2026-12-16 21:54:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-250 Redo（驗收失敗退回修正）

Task ID: SA-250
分支: SA-250-swe-20261520
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-250-swe-20261520
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-250-swe-20261520.md

git log --oneline main..HEAD:
a8724892 SA-250: Redo 子代理 system prompt 明確標示子代理身份

退回原因（docs/acceptance/SA-250.md）：
- AC-239-02 ❌：`ommd agent-prompt --json` 列出的 default/explorer/claude-code-guide/code-review/plan 五種代理類型各自 `prompt` 欄位皆未含「子代理」，與 REQ-239 FR-239-02 / AC-239-02 不符（可重現的黑箱行為缺陷）。
- AC-239-01 / AC-239-03：⏭（模型端點 127.0.0.1:4000 回 HTTP 402，非實作缺陷，未動；不在本次修正範圍）。

修正（逐條對應退回原因，只修本任務問題）：
- crates/oh-my-moda-agent/src/agent.rs：在 5 種內建代理類型的 `prompt` 字串末尾追加「子代理（subagent）」身份標示，使 `ommd agent-prompt --json` 的 `prompt` 欄位含「子代理」，滿足 FR-239-02 / AC-239-02。不複製主代理 system prompt（NFR-239-01），保留原英文內容以維持行為一致性（FR-239-01）。
- docs/notes/swe/SA-250.md：補寫 2026-12-16 Redo 筆記（結果、根因、教訓）。

驗收條件：
- AC-239-02：預期 PASS（`ommd agent-prompt --json` 輸出的 5 種代理類型 `prompt` 欄位皆含「子代理」）。
- AC-239-01 / AC-239-03：⏭（端點 402，保持跳過）。

測試：
- cargo check --workspace --tests：通過（編譯無誤）。
- cargo test --workspace --no-fail-fast：唯一失敗 `commands::import::tests::build_plan_codex_extracts_model_from_toml` 為 pre-existing 與本 REQ 無關（import/toml 設定路徑斷言，未碰 agent.rs；與子代理 system prompt 無關）。

本次不合併、不移除 worktree、不直接執行 gh，交由推進器後續處理（review tab → merge-guard/CI → platform pr-merge.sh）。
