**Task ID:** SA-425
**PR:** #1236 https://github.com/wusung/oh-my-moda/pull/1236
**分支：** SA-425-swe-20263070
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-425-swe-20263070
**Head：** c1dba3b707bca5d13c02adbdbd964627bdebf081
**標題：** SA-425: 子代理模型環境變數
**開立：** task_pr.py 2027-01-02 12:09:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-425
Branch: SA-425-swe-20263070
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-425-swe-20263070
Handoff: handoff/SA-425-swe-20263070.md

Commits (main..HEAD):
$(git log --oneline main..HEAD)

Changed files:
- crates/oh-my-moda-agent/src/tool/agent/child_model.rs: 新增 CLAUDE_CODE_SUBAGENT_MODEL / OMMD_SUBAGENT_MODEL 作為模型優先序第 3 層（FR-175-17）；_FORCE 時略過 explorer/plan 例外（FR-175-18）；來源為設定檔時不得換供應商（PM 2027-01-01）。
- crates/oh-my-moda-agent/src/tool/agent/child_model/tests.rs: 更新 choose 呼叫簽名（新增 agent_type_name 與 force 參數）。
- crates/oh-my-moda-agent/src/tool/agent.rs: _FORCE=1/true 時從 Agent schema 移除 model 參數，忽略工具參數與定義的 model，所有非 fork 子代理（含 explorer）使用環境變數值（FR-175-18）。
- crates/oh-my-moda-cli/tests/it/main.rs: 註冊 sa425_subagent_model_env 測試模組。
- crates/oh-my-moda-cli/tests/it/sa425_subagent_model_env.rs: 新增整合測試（AC-175-19、20）。

驗收條件：
- AC-175-19：只設 CLAUDE_CODE_SUBAGENT_MODEL=B，general-purpose → 子代理請求為 B；定義 model: C → C；定義 inherit → 主會話模型；explorer/plan → 主會話模型；B 不在 availableModels → 改用主會話模型。
- AC-175-20：_FORCE=1 時，參數 C、定義 C/inherit、explorer 皆送 B，且 Agent schema 沒有 model；_FORCE=0 且定義 model: C → C；只設 _FORCE=1 → 主會話模型。
- module_lint OK；quick_test sa425_ 12 通過；oh-my-moda-agent --lib 1759 通過。
