**Task ID:** SA-425
**PR:** #1236 https://github.com/wusung/oh-my-moda/pull/1236
**分支：** SA-425-swe-20263070
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-425-swe-20263070
**Head：** ba0c6d9da5ec65a0719a1be2913013c7d1a7d941
**標題：** SA-425 choose() 定義 model: inherit 不再被環境變數後援層覆蓋
**開立：** task_pr.py 2027-01-02 13:24:38（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-425
Branch: SA-425-swe-20263070
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-425-swe-20263070
Handoff: handoff/SA-425-swe-20263079.md

Commits (main..HEAD):
ba0c6d9da5 SA-425: 子代理 choose() 定義 model: inherit 不再被環境變數後援層覆蓋
c1dba3b707 SA-425: 子代理模型環境變數 CLAUDE_CODE_SUBAGENT_MODEL / _FORCE

Changed files:
- oh-my-moda/crates/oh-my-moda-agent/src/tool/agent/child_model.rs：`choose()` 環境變數後援層增加守衛，定義已有 model（含 "inherit"）則不啟用 env 層，採用定義／會話模型（AC-175-19、FR-175-17、FR-175-16 第 2 項）。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/sa425_subagent_model_env.rs：補 sa425_def_inherit_env_real_use_session（定義 inherit＋環境變數為實際模型 → 子代理仍採會話模型），覆蓋 SA-425-verify-fail.md 指出的測試缺口。
- docs/notes/swe/SA-425.md：新增 swe-20263079 輪次筆記（結果／根因／教訓）。

本次修正與原因：PR #1236 review agent FAIL（SA-425-verify-fail.md）。CLAUDE_CODE_SUBAGENT_MODEL 設為實際模型且代理定義 model: inherit 時，子代理錯誤請求環境變數的模型而非會話模型。`defined.model.filter(...)` 剝除 "inherit" 後，env 後援層缺少「定義已有 model 則跳過」的守衛，遂回傳 `Choice::Named(env)`。修正後定義層（含 inherit）優先於第 3 層環境變數；_FORCE 行為不變（_FORCE 時 build_exec_subagent 已將 defined.model 設為 None）。

驗收條件：
- AC-175-19：只設 CLAUDE_CODE_SUBAGENT_MODEL=B，general-purpose → 子代理請求 B；定義 model: C → C；定義 inherit → 主會話模型；explorer/plan → 主會話模型；B 不在 availableModels → 改用主會話模型。
- AC-175-20：_FORCE=1 時，參數 C、定義 C/inherit、explorer 皆送 B，且 Agent schema 沒有 model；_FORCE=0 且定義 model: C → C；只設 _FORCE=1 → 主會話模型。
- module_lint OK；quick_test sa425_ 13 通過；oh-my-moda-agent --lib child_model 5 通過。
