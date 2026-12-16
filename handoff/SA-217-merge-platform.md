**Task ID:** SA-217
**PR:** #200 https://github.com/wusung/oh-my-moda/pull/200
**分支：** SA-217-swe-20261471
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-217-swe-20261471
**Head：** 5fa6f0f82c6a6be5c675d2bc833a222afe7ef4cc
**標題：** SA-217 Redo 調查：確認程式碼無缺陷，QA 失敗因測試舊二進位檔
**開立：** task_pr.py 2026-12-16 14:51:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-217
Branch: SA-217-swe-20261471
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-217-swe-20261471
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-217-swe-20261471.md

Commits (main..HEAD):
5fa6f0f8 SA-217: Redo 調查驗收失敗根因，確認程式碼無缺陷（QA 測試舊二進位檔 78bf1e5c，非 main）

本次修正與原因：
- 本 Redo 經過調查，確認 SA-217 程式碼本身**無缺陷**，故未作任何程式碼修改。
- QA 失敗（docs/acceptance/SA-217.md，2026-12-16）係因測試二進位檔 `78bf1e5c`（oh-my-moda-cli 0.6.0-rc.3，deployed 2026-12-15，tasks D-019 SA-206 SA-212 SA-248，不含 SA-217），且 `78bf1e5c` 並非 main 祖先（來自 release/v0.6.0 回溯線），不含 agent-prompt 子命令，故 AC-217-01／02 回 `error: unexpected argument` rc=2。
- 主樹程式碼已正確實作：位置參數 `<agent> <prompt>`（args.rs AgentPromptArgs）、名稱／標籤解析（resolve_agent）、拋棄式 Agent 執行（forward_subagent，不寫 memory／主會話歷史，AC-217-03），cargo test --workspace --no-fail-fast 全綠（exit 0，AC-217-05）。以已編譯的 target/debug/ommd 實測 `agent-prompt reviewer "..."` 正確解析位置參數，錯誤僅為「agent not found: 'reviewer'」（此環境未載入 reviewer，符合 AC-217-01「假設 reviewer 已載入」前提）。

驗收條件（REQ-217）：
- AC-217-01：程式碼支援，待部署 main 後以載入 reviewer 代理的沙盒重測。
- AC-217-02：程式碼回「agent not found: ...」rc=1，符合；同上待重測。
- AC-217-03：forward_subagent 拋棄式 Agent，不寫 memory／主會話歷史，符合。
- AC-217-04：resolve_agent 支援名稱（精確比對）與標籤（子字串比對），符合。
- AC-217-05：cargo test --workspace 全綠，符合。

建議後續：
1. platform 將 main 部署為 ommd 執行檔（deploy-ommd.sh，使用 CI release-bin artifact）。
2. QA 以新部署的二進位檔重跑 tests/acceptance/SA-217.sh（docs/acceptance/SA-217.md）。
3. QA 實測 PASS 後，PM 判定，lead 將 backlog SA-217 狀態改為 Deployed。
4. 本 PR 不含程式碼變更，僅記錄 Redo 調查結果；是否合併由 review／lead 裁決。

不合併、不直接執行 gh、不移除 worktree；推進器之後會關本 tab。
