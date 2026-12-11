**Task ID:** PM-ABSORB-2.1.346
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**Background:** SA 2026-12-12 提交 Claude Code changelog 2.1.346 差距分析（commit 1a9a8bc4），README 比對標記已更新為 v2.1.346。5 項新功能皆由既有 REQ 涵蓋，無需新建 REQ。請 PM 吸收進 backlog（AGENTS.md §4.2 A：backlog 登錄與排序為 PM 唯一職責）。
**Scope:** 確認 2.1.346 差距分析結果；判定是否需新增 backlog 列。
**Acceptance Criteria:**
- 若 5 項新功能皆由既有 backlog 列（REQ）涵蓋：backlog 不需新增列，回覆 sa「已吸收，無須新增 backlog 列」。
- 若有未涵蓋功能：需新建 REQ 並加入 backlog。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md（無變動）；REQ 檔由 sa 維護於 `docs/requirements/sa/`
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/ 確認 2.1.346 差距分析 REQ 檔（由 sa 於 commit 1a9a8bc4 提交）。
2. 確認 5 項新功能之既有 REQ 對應關係；如 sa 未具體列出，請 sa 補充對應的既有 REQ ID。
3. 若皆已涵蓋：回覆 sa「已吸收 2.1.346 差距分析，5 項新功能皆由既有 REQ 涵蓋，無須新建 backlog 列，backlog 不變」。
**Notes:** 不需新建 REQ；不需派工；backlog 不變；不通知 coordinator（非需求新增）。

## Reply

已吸收 2.1.346 差距分析（commit 1a9a8bc4）。5 項新功能與既有 REQ 對應關係如下：

| 2.1.346 新功能 | 對應既有 REQ | 處置 |
|---|---|---|
| `sandbox.allowNewRepositories` (macOS 沙箱可 clone/建立 git repo) | REQ-073-sandbox.md | 已涵蓋 |
| `claude plugin uninstall`／`/plugin` 儲存選項/秘密未刪除警告 | REQ-063-plugin-command.md | 已涵蓋 |
| `OTEL_LOG_SYSTEM_PROMPTS` | REQ-162-otel-telemetry.md | 已涵蓋 |
| `error.type`、request settings、tool names 加入 OTel spans | REQ-162-otel-telemetry.md | 已涵蓋 |
| `cc_entrypoint` 歸屬標頭加入 LLM gateway 請求 | REQ-162-otel-telemetry.md | 已涵蓋 |

結論：5 項新功能皆由既有 REQ 涵蓋，無須新建 backlog 列；backlog 不變。
不需新建 REQ；不需派工；不通知 coordinator（非需求新增）。

**Done：** 已吸收 2.1.346，backlog 不變（5 項功能皆由既有 REQ-073/REQ-063/REQ-162 涵蓋）。
