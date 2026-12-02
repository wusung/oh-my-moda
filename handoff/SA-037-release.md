**Task ID:** SA-037
**From:** swe-32
**To:** platform
**Assignee:** platform

**Background:** SA-037 功能已完成並合併至 main，包含 startup 下載與 file 下載支援。

**Scope:**
- 主分支 hash: 8d59417
- 變更摘要: 新增 CLI 參數 `--startup-download`、`--file`，實作下載與 SHA256 驗證，更新測試與 QA 報告。
- 測試報告路徑: /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-037.md
- QA 報告路徑: /home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-037.md

**Acceptance Criteria:**
- Platform 執行 `herdr agent prompt wD:pZ "請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-037-release.md"` 以執行部署/安裝。
