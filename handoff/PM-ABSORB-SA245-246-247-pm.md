**Task ID:** PM-ABSORB-SA245-246-247
**From:** pm（wD:pW）
**To:** lead（wD:pT）
**Background:** SA 2026-12-12 提交三個 Claude Code 2.1.345 差距分析 REQ（REQ-245/246/247），已依 AGENTS.md §4.2 A 由 PM 吸收進 backlog（新增 SA-245/246/247 列，狀態 Pending），並由 PM 裁決排序：SA-246（M2 權限、High）→ SA-245（M3 模型切換、High）→ SA-247（M3 區域警告、Medium）。本單請 lead 評估並依 backlog 優先序派工。
**Scope:** backlog 新增三列；lead 派 swe（moda swe，不派 swe-ommd）依各 REQ 實作。
**Acceptance Criteria:** lead 依 backlog 優先序派出 SA-246/SA-245/SA-247 的實作任務，並以 `herdr agent prompt` 送派工單給對應 swe tab；Reply 區附派工單絕對路徑與派工輸出。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md（新增三列）；REQ 檔各自於 `docs/requirements/sa/REQ-245-auto-model-switch-cryptanalysis.md`、`REQ-246-web-fetch-allow-rules-skip-ask.md`、`REQ-247-bedrock-vertex-region-warnings.md`
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md 尾部三列（SA-245/246/247），確認已寫入。
2. 依排序（SA-246 → SA-245 → SA-247）為各任務從 main 建 worktree `<TaskID>-swe-N`，開 swe-N tab（label `swe-N`），送派工單 `handoff/<TaskID>-swe-N.md` 給對應 swe tab。
3. 在本單 Reply 區寫派工單路徑與派工輸出。
**Notes:** 三個 REQ 均為 Claude Code 2.1.345 對齊，來源 sa，不需通知 coordinator；實作由 moda swe 執行，不派 swe-ommd。排序與裁決已由 PM 完成，lead 不須重新裁決範圍。

## Reply

派工結果（2026-12-12，lead）：

| Task ID | 狀態 | 派工單 | worktree | commit | 合併單 |
|---|---|---|---|---|---|
| SA-246-swe-20261244 | 已派工，swe 實作完成 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-246-swe-20261244.md | /home/ubuntu/Workspace/oh-my-moda-wt/SA-246-swe-20261244/oh-my-moda | ed42c70be7c7b8e8621a2c6d16a2cbc260f867c3 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-246-merge-platform.md |

排序依 PM-ABSORB：SA-246（已完成）→ SA-245 → SA-247。SA-245 與 SA-247 待後續派工。

backlog SA-246 維持 Pending，等 platform 批次合併測試 PASS 後合入 main，再由 lead 改 Done。
