**Task ID:** SA-175
**PR:** #173 https://github.com/wusung/oh-my-moda/pull/173
**分支：** SA-175-qa-20261215
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-qa-20261215
**Head：** 5c5d3daad52e51991aa671cfdf4c17a3058b43ca
**標題：** QA audit SA-175: PASS (model allowlist governance)
**開立：** task_pr.py 2026-12-15 14:23:46（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-175
Branch: SA-175-qa-20261215
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-qa-20261215/oh-my-moda
Head: b4342c5e6f2b179157562b3075458eea7c88be25

本 PR 將 lead 對 SA-175（模型選擇治理 availableModels/deniedModels/availableModelsMatch/enforceAvailableModels）的 QA 每日隨機抽審（§4.2 D，QA-SAMPLE-procedure-lead.md）紀錄 commit 並開 task PR。

1. oh-my-moda/docs/qa/audit/SA-175.md（new）：QA 抽審 AUDIT PASS（15 項 AC 全判定 PASS；AC-175-10 單元通過，端到端接線交 SA-174 跟進，非 SA-175 缺陷）

獨立證據（真實輸出，於 SA-175-qa-20261215 worktree 執行）：
- cargo test -p oh-my-moda-config -- req175 → 29 passed; 0 failed
- cargo test -p oh-my-moda-agent --test agent_validation_test subagent_model_rejected → 1 passed; 0 failed
- cargo test --workspace --no-fail-fast → 所有 crate ok，0 failed

不合併、不直接執行 gh；合併由 pr-merge.sh / 推進器依 merge-guard、CI、review 判定。
**純文件：** 是
Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #163 de9884b88f7bd5d93d6b657c8c2b98aa1685c278（pr_merge.py）

**已合入：** PR #173 1b22d4dfb2c1093340fec249db2b0978e5f3e6e0（pr_merge.py）
