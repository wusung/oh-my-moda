**Task ID:** D-085
**PR:** #557 https://github.com/wusung/oh-my-moda/pull/557
**分支：** D-085-swe-20262114
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-085-swe-20262114
**Head：** fee926f2dba6bb95e40176e840f8daf381bbcc03
**標題：** D-085: 主代理 system prompt 不附加子代理後綴
**開立：** task_pr.py 2026-12-21 07:36:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-085 缺陷修正：主代理 system prompt 誤附加子代理後綴（REQ-239）。

背景：subagent/builtin.rs 的 builtin() 會把 SUBAGENT_SUFFIX（"你是子代理…"）附加
到所有內建類型（含 default）的 prompt；主代理以 default_agent_type 未設時回退
"default"，導致每個主會話的 system prompt 都帶子代理後綴。

變更：
- crates/oh-my-moda-agent/src/subagent/builtin.rs：builtin() 不再於登記時附加
  後綴；SUBAGENT_SUFFIX 改 pub(crate)
- crates/oh-my-moda-agent/src/subagent.rs：builtin 子模組改 pub(crate)
- crates/oh-my-moda-agent/src/agent.rs：Agent 新增 is_subagent 欄位（預設 false）；
  system_prompt_parts 僅在 is_subagent 時疊加 SUBAGENT_SUFFIX；build_exec_agent
  設定 is_subagent = true
- crates/oh-my-moda-agent/src/tool/agent.rs：AgentTool 子代理執行路徑設定
  is_subagent = true
- 新增測試：主代理 system 不含後綴、子代理含後綴；內建 prompt 登記不含後綴

驗證：
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：除 3 項既有 auth 環境競爭紅燈外全通過
 （與 D-085 無交集）
- scripts/py/module_lint.py：MODULE-LINT OK 499

Commit fee926f2d，branch D-085-swe-20262114，worktree
/home/ubuntu/Workspace/oh-my-moda-wt/D-085-swe-20262114/oh-my-moda。
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-085-swe-20262114.md

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #557 19afe7cbd0e5b22412b26145e0e67ac032f3f38b（pr_merge.py）
