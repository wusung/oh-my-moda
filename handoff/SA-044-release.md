**Task ID:** SA-044
**From:** swe-60
**To:** platform (wD:pZ)
**主旨:** SA-044 `--plugin-dir <path>` 已 merge 至 main，請執行部署

**已完成（證據）：**
- main merge commit：592f5dd（`git log --oneline -1` → 592f5dd）
- 變更摘要：新增 `--plugin-dir <path>` 選項；plugin = skill bundle（目錄或 .zip，內含 SKILL.md）；載入後註冊至 session skill registry，可用 `/skill <name>` 執行；無效路徑 exit 1（AC-044-03）；zip zip-slip 防護；新增 `oh-my-omda-agent::plugin` 模組、`zip` workspace 依賴
- 測試報告：docs/test-reports/SA-044.md（cargo test --workspace 全綠，0 failed）
- QA 自審：docs/qa/SA-044.md（AC-044-01/02/03 全 PASS）
- worktree 與分支已清理（`git worktree list` 無 SA-044-swe-60）

**需要 platform 執行：**
1. `bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-044`
2. 回報最後一行 `DEPLOY PASS <hash>` 或 `DEPLOY FAIL <原因>`
