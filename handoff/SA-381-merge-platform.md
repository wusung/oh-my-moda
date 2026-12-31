**Task ID:** SA-381
**PR:** #967 https://github.com/wusung/oh-my-moda/pull/967
**分支：** SA-381-swe-20262601
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-381-swe-20262601
**Head：** 51fa6dcab275b20a49ed56f4428ae9c78f379952
**標題：** 代理檔的 maxTurns、permissionMode 生效，其他入口載入代理檔
**開立：** task_pr.py 2026-12-29 14:26:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-381（第 1b 段：permissionMode 與信任、maxTurns、其他入口）
分支：SA-381-swe-20262601（worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-381-swe-20262601/oh-my-moda，基於 main 64c5c9302，合併 main ea7000089 後無衝突）
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-381-swe-20262601.md

git log --oneline main..HEAD：
51fa6dcab SA-381: 併入 main（ea5bdccc1，含 #961、#965）
7e50dbe53 SA-381: usage.md 改用使用者用語
24b8e3c00 SA-381: 文件。記錄 1b 段行為變更（permissionMode 信任、maxTurns、其他入口）
09a78d123 SA-381: maxTurns 在 -p 生效，補工具上限與入口測試
18caf7346 SA-381: maxTurns 套用到子代理，其他入口載入代理檔（裁決 7 與 8）
6454d81ab SA-381: 重寫 permissionMode 整合測試
ecc6cecf9 SA-381: 修正代理檔權限模式的信任判定
81754b639 SA-381: 代理檔 permissionMode 套用與信任判定（裁決 1-5）

改了哪些檔與原因（SA-381 本單產品碼與測試）：
- oh-my-moda-agent/src/loop_/loop_guard.rs：LoopGuard::new 接收 agent_max_turns，與既有上限取較小者；LimitSource::AgentDefinition 訊息為「maxTurns in the agent definition」。
- oh-my-moda-agent/src/loop_/max_turns.rs、max_turns/tests.rs、streaming.rs：streaming 傳 self.max_turns；單元測試改用 TEST_LIMIT，補齊 (None, Some) 為代理值的情況。
- oh-my-moda-agent/src/agent.rs、agent/loop_setup.rs、tool/agent.rs、subagent.rs、subagent/files/parse.rs：maxTurns 傳遞至 exec_agent 與 build_exec_subagent；maxTurns 從 UNSUPPORTED 移除（現已套用）；subagent/agent_mode.rs 新增共用模式套用函式。
- oh-my-moda-cli/src/commands/agent_prompt.rs、subagent/mod.rs、session_agent.rs：共用 register_agent_files，agent-prompt 與 subagent create 載入代理檔（--bare、--safe-mode 不載入）。
- oh-my-moda-cli/tests/it/sa381_permission_mode.rs、sa381_agent_limits.rs、sa381_agent_files.rs：整合測試（20 列模式表格、工具上限、maxTurns、--agent、AC-332-12 符號連結、其他入口）。
- docs/usage.md、docs/notes/swe/SA-381.md：記錄 v0.12.0 起的行為變更。

行為變更：
- 專案代理檔的 acceptEdits／auto 需資料夾本身已受信任（TrustLevel::Exact），否則設為 None 並沿用主會話模式、警告一次；accept 視為無效值（與 --agents 相同）。--agents 與使用者層不受此限。信任以 Winner.folder 判定，不可使用 trust::evaluate（--trust-workspace 時對任何資料夾都回 Exact）。
- maxTurns 在 -p 生效：-p 預設無上限（None）時用代理的值；與既有上限取較小者；達到上限的收尾沿用既有流程；移除 maxTurns「不會套用」警告。
- omod agent-prompt、ommd subagent create 載入代理檔（--bare、--safe-mode 除外），警告印到 stderr，--json 的 stdout 不變。
- 工具上限：不改產品碼，以 subagent_tools_never_exceed_the_main_session 確認子代理工具為主會話子集（AC-332-08）；--agent 選用的代理 tools 清單不限制子代理（SA-035 既有設計）。

測試 run 編號（合併 main 後重跑，全部通過）：
- oh-my-moda-config --lib trust：21 passed（run 52456852338）
- oh-my-moda-agent --lib subagent：75 passed（run 52460647533）
- oh-my-moda-agent --lib plan_mode：6 passed（run 52457578589）
- oh-my-moda-agent --lib loop_：101 passed（run 52457795983）
- oh-my-moda-cli sa381_：28 passed（run 52460886095）
- oh-my-moda-cli sa359_mcp_：39 passed（run 52461152047）
- oh-my-moda-agent d292_：2 passed（run 52461908079）
- oh-my-moda-cli sa355_：37 passed（run 52462225101）
- oh-my-moda-cli d313_：7 passed（run 52458242345）
- oh-my-moda-cli sa035_：55 passed（run 52458474202）
- oh-my-moda-cli sa217_：10 passed（run 52458758281）
- oh-my-moda-cli sa017_：24 passed（run 52459863688）
- module_lint.py：MODULE-LINT OK 1273；未調高基準

未涵蓋：effort（模型請求端沒有對應，維持 1a 警告，待另立項目）、from userSettings.（B5 訊息）、FR-332-05、FR-332-14、hooks、mcpServers、主會話以 --agent 執行時的 permissionMode（維持現狀）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #967 89c7a37fe1a6ab0a3bc7f1b154ffa9854e5acd7f（pr_merge.py）
