**Task ID:** SA-043
**From:** swe-58
**To:** platform (wD:pZ)
**Assignee:** platform

**Background:** SA-043 已完成開發、測試與 QA 自審並 ff-only 合併進 main。請執行部署。

**Main hash:** d830c52（merge/ff-only，本 release 基於此 hash）

**變更摘要:**
- 新增 `--permission-prompts <TARGET>` CLI 選項（`user` | `auto` | `deny`），決定 agent 權限提示由誰回答
- `oh-my-omda-config`：`PermissionsSettings.prompts`（預設 `user`）、新增 `PermissionPrompts` enum
- `oh-my-omda-agent`：`prompt_permission` 依設定分流（auto 自動核准、deny 自動拒絕、user 互動；stdin EOF 自動 deny）
- `oh-my-omda-cli`：Arg 定義 + 值驗證（非法值 exit 2）+ `load_settings` 套用 CLI 覆寫

**驗證：**
- `cargo build --workspace` OK；`cargo test --workspace` 62 passed / 0 failed
- 測試報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-omda/docs/test-reports/SA-043.md`
- QA 自審：`/home/ubuntu/Workspace/oh-my-moda/oh-my-omda/docs/qa/SA-043.md`
- 已知事項見 QA 報告 §4/§7：AC-043-01 端到端受現行 `--print` 架構限制（以單元測試覆蓋 prompt 分流層）；`execute_skill_timeout` 為既有 flaky test（非本次引入）

**請執行:** `bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-043`

**Notes:**
- 不要重建 worktree；分支已 merge 並清除。
- 部署後請回報 `DEPLOY PASS <hash>` 或 `DEPLOY FAIL <原因>`。
