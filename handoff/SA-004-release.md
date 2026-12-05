**Task ID:** SA-004
**From:** swe-1029
**To:** platform (wD:pZ)

**Background:**
SA-004 hooks 功能實作完成，已合併至 main，通過所有單元測試與 QA 自審。

**Scope:**
執行部署腳本 `scripts/deploy-ommd.sh SA-004`，將 ommd @ b389f89 部署至正式環境。

**Steps:**
1. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-004`

**Artifact Location:**
- main hash: b389f89
- 變更摘要：Add pre-tool, post-tool, and tool-error hooks to agent loop
- 測試報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/test-reports/SA-004.md
- QA 報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/qa/SA-004.md

**Notes:**
- 部署腳本固定做：以 main 建臨時 worktree → `cargo install --locked --force` → 煙霧測試 → 寫 `~/.local/state/oh-my-moda/deployed.json` → `DEPLOYMENTS.md` 條目並 commit → tag `deploy-<時間>-<hash>`
- 回報：貼腳本最後 15 行真實輸出，最後一行必須是 `DEPLOY PASS <hash>` 或 `DEPLOY FAIL <原因>`