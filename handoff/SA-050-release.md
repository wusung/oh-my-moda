# SA-050 Release

## Task ID
SA-050

## From
swe-1004

## To
platform

## Background
實作 MCP `--restricted` 模式，限制 MCP server 只能執行 `allowed_commands` 內的指令。

## Scope
- 新增 `--restricted` flag 與互斥檢查
- 新增 `allowed_commands` 限制邏輯
- 測試與 QA 報告完整

## Acceptance Criteria
- `--restricted` 開啟時，只有 `allowed_commands` 內的指令可執行
- `--restricted` 與 `--dry-run` 互斥
- 測試與 QA 報告已驗證

## Artifact Location
- **Main hash**: `da0b025`
- **變更摘要**:
```
 M crates/oh-my-omda-agent/src/tool/mcp.rs
 M crates/oh-my-omda-cli/src/main.rs
 M crates/oh-my-omda-config/src/mcp.rs
 M crates/oh-my-omda-agent/tests/mcp_strict_test.rs
 A docs/qa/SA-050.md
 A docs/test-reports/SA-050.md
```
- **測試報告**: `/home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-050.md`
- **QA 報告**: `/home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-050.md`

## Steps
1. Bash: `bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-050`

## Notes
- 禁止實作或修改 `--dry-run` 或其他功能
- `--restricted` 與 `--dry-run` 互斥檢查在 MCP server 啟動前完成