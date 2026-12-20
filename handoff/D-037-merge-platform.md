**Task ID:** D-037
**PR:** #438 https://github.com/wusung/oh-my-moda/pull/438
**分支：** D-037-swe-20261900
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-037-swe-20261900
**Head：** c2e17bc14a4156fec4f37ea7eafd87747613831c
**標題：** D-037: subagent 沿用父 agent model，tool_use 照主 agent 路徑執行並續行
**開立：** task_pr.py 2026-12-20 05:33:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-037
**分支：** D-037-swe-20261900
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-037-swe-20261900
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-037-swe-20261900.md（範圍正本 /home/ubuntu/Workspace/oh-my-moda/handoff/archive/D-037-swe-20261897.md）

## git log main..HEAD
c2e17bc14 D-037: subagent 沿用父 agent model，tool_use 照主 agent 路徑執行並續行

## 重現與定性
- stub（SA-137.sh #2，部署 ommd 0.8.0-rc.3）：FAIL；subagent 端請求數=1、無 tool_result、Agent 結果 `{"output":"","status":"completed",…}`。
- 根因：`AgentTool` 自建 `ModaModel`（OpenAI `/chat/completions`、model 固定 `"moda"`）；主 agent 用 `AnthropicModel`（`/v1/messages`）。subagent 收到 Anthropic 格式回應，`choices[0]` 不存在 → text／tool_calls 皆空 → loop 判為最終回答。非 loop 解析或工具註冊問題；真實端點下同樣打錯協定與模型名。
- 真實模型：本環境 shell 無模型憑證環境變數，主 agent 即報 `no API key configured`，未能實測（不讀金鑰檔）。

## 改檔與原因
- `crates/oh-my-moda-agent/src/tool/agent.rs`：預設 model 改依 settings 建 `AnthropicModel`（同 CLI `build_model` 來源）；model 以 Mutex 包裝並加 `set_model`。
- `crates/oh-my-moda-agent/src/tool/agent/parent_model.rs`（新檔）：`Agent::model_shared_with_subagents`，`run()` 建 loop 前把父 agent 當下 model 交給 Agent 工具（對標 Claude Code：subagent 預設繼承主對話 model；含 `/model` 切換、巢狀 subagent）。
- `crates/oh-my-moda-agent/src/agent.rs`：`run()` 一行替換，淨 0 行（agent.rs 維持 800、`Agent::run` 維持基準 109）。
- `crates/oh-my-moda-agent/tests/subagent_tool_exec_test.rs`：stub 模型只交給主 agent，subagent 須沿用父 model 才打得到 stub。
- 權限判定、denyInsteadOfPrompting、PreToolUse hook：subagent 本即跑 `AgenticLoop`（同 settings），修正後實際被觸及；未改 loop_.rs／is_error（D-038、D-035 範圍）。

## 測試
- 新測試 2/2 PASS：(a) subagent write 成功、第 2 次請求帶 tool_result、主回合續行；(b) `denyInsteadOfPrompting=true` 檔案未建立、subagent 第 2 次請求帶 denyInsteadOfPrompting 拒絕、續行（AC-128-02）。拿掉 agent.rs 同步行時 2/2 FAIL（subagent 0 次請求），證明測試有效。
- `cargo check --workspace --tests`：Finished。
- `cargo test --workspace --no-fail-fast`：僅 `tool::todo::tests::remove_removes_item` 失敗（既有 env 競態，D-039）；單獨重跑 6/6 ok。
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 336。
- SA-137.sh（以 cargo test 產出之 target/debug/ommd）：#2 PASS（subagent 請求數=2、收到 denyInsteadOfPrompting 拒絕、Agent output=SUBAGENT_TURN_CONTINUED）；#1、#3、#5、#6 PASS；#4 FAIL 屬 main 既有變動（c5ad76799..main 的 SA-254／D-009 後拒絕訊息為 `Write（denyInsteadOfPrompting：per-call approval required）`，不含 `(main_out.txt)`），非本單改動。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #438 2f449ea662ffd4ba9c6b85175d22977a7d5ee302（pr_merge.py）
