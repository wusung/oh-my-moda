**Task ID:** SA-381
**PR:** #957 https://github.com/wusung/oh-my-moda/pull/957
**分支：** SA-381-swe-20262588
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-381-swe-20262588
**Head：** 153400c71aa89ce9b9e203528dddf254331f9c0b
**標題：** 載入 .claude/agents 代理檔（1a）
**開立：** task_pr.py 2026-12-29 11:08:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-381
**分支：** SA-381-swe-20262588
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-381-swe-20262588

## 本次修正（退回 verify-fail：CI NEWFAIL d084）
- 失敗項：`d084_subagent_tools::only_unknown_names_leaves_no_tools_and_warns`（run 52434582654）。產品行為依 AC-332-07 正確；舊測試驗證已取代的行為。
- 改寫為 `only_unknown_names_refuses_to_spawn`：斷言 2 次請求（無子代理請求）、`tool_result` `is_error` 為 true、訊息含 `would be spawned with zero tools`、標記檔不存在。
- 舊 stderr 警告只在子代理 apply 時印出；拒絕路徑不印，故不再斷言。
- 併入 main（含 D-313 PR #955）：`tool/agent.rs` 保留 `mod listing` 與 `mod parent_mode`，合併 commit 153400c71 已經 lead 審查通過。
- 筆記：`docs/notes/swe/SA-381.md` 新增 2026-12-29 swe-20262598 節。

## 測試（GitHub，合併後 HEAD）
- `oh-my-moda-cli d084_`：11 passed（run 52437814892）
- `oh-my-moda-cli sa381_`：14 passed（run 52438016306）
- `oh-my-moda-cli d313_`：7 passed（run 52438304832）

## 未涵蓋（沿用 1a 範圍，見原說明）
同原 PR 說明「未涵蓋」段。

## 本分支 commit

### lead 量測：NFR-332-01（2026-12-29，CI 執行檔 `153400c71`）

`-p` 從啟動到第一個模型請求，0 與 100 個代理檔（`~/.claude/agents`，每檔約 2 KB）交錯各 25 次：中位數 69.2 ms 與 85.8 ms，差 16.6 ms（上限 50 ms），**達標**。這個差值含請求變大的成本，實際載入時間不會更長。100 個代理都確認出現在請求中。

**已合入：** PR #957 c3dc09310cd45188ba29598be0a333a626136d73（pr_merge.py）
