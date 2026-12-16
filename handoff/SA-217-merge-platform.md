**Task ID:** SA-217
**PR:** #200 https://github.com/wusung/oh-my-moda/pull/200
**分支：** SA-217-swe-20261471
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-217-swe-20261471
**Head：** 73505cb78a727230b2357e5ecc55212dc91bf0c6
**標題：** SA-217 Redo 調查：確認程式碼無缺陷，QA 失敗因測試舊二進位檔
**開立：** task_pr.py 2026-12-16 15:04:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-217
Branch: SA-217-swe-20261471
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-217-swe-20261471
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-217-swe-20261473.md

Commits (main..HEAD):
73505cb7 SA-217: PR #200 merge-guard FAIL 補「純文件：是」並補寫 swe-20261473 筆記
5fa6f0f8 SA-217: Redo 調查驗收失敗根因，確認程式碼無缺陷（QA 測試舊二進位檔 78bf1e5c，非 main）

本次修正與原因：
- PR #200 於 head 5fa6f0f8 被 merge-guard 擋下：crates/ 沒有程式碼變更，判定「程式碼任務沒有程式碼」。經調查，SA-217 的 agent-prompt 子命令（REQ-217：d9b8176d 實作、69f3bad8 修 commands/agent_prompt.rs 兩處編譯錯誤）已併入 main；`cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全綠（AC-217-05），程式碼本身無缺陷。本輪因此不改程式碼，僅補寫 docs/notes/swe/SA-217.md 2026-12-16 swe-20261473 筆記（結果、根因、教訓，見上述 commit）。
- QA 失敗係測試二進位檔 78bf1e5c（oh-my-moda-cli 0.6.0-rc.3，非 main 祖先，不含 agent-prompt 子命令），非主樹程式缺陷；以已編譯 target/debug/ommd 實測 `ommd agent-prompt reviewer "..."` 正確解析位置參數，錯誤僅為「agent not found: 'reviewer'」（此環境未載入 reviewer，符合 AC-217-01「假設 reviewer 已載入」前提）。

**純文件：** 是

驗收條件（REQ-217）：
- AC-217-01：程式碼支援位置參數 `<agent> <prompt>`（AgentPromptArgs），待部署 main 後以載入 reviewer 代理的沙盒重測。
- AC-217-02：代理不存在時回 `agent not found: ...`、rc=1，同上待重測。
- AC-217-03：forward_subagent 拋棄式 Agent，不寫 memory／主會話歷史。
- AC-217-04：resolve_agent 支援名稱精確比對與標籤子字串比對。
- AC-217-05：`cargo test --workspace --no-fail-fast` 全綠（exit 0，本機已驗證）。

**已合入：** PR #200 0ef3fb569676c3a278ff4e45518da75bbea29041（pr_merge.py）
