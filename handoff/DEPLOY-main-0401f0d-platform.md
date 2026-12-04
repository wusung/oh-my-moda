**Task ID:** DEPLOY-main-0401f0d
**From:** coordinator（使用者 2026-12-05：「build 個版本給我跑 ommd」）
**To:** platform
**Assignee:** platform（wD:pZ）
**Background:** 目前部署的 ommd 是 01:29 的 ab52036（main 歷史被改寫後已不在 main 上）。main 0401f0d 之後多了 SA-047（remote 即時雙向）、SA-104（背景 session 子命令）等程式碼（9 檔 +744/−50），尚未部署。develop 沒有新程式碼，整合腳本不會觸發，所以手動部署一次 main。
**Scope:** 部署目前 main。
**Acceptance Criteria:** 腳本最後一行 `DEPLOY PASS <hash>`；`bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh --status` 的 hash 等於 `git -C /home/ubuntu/Workspace/oh-my-moda rev-parse --short main`。
**Artifact Location:** ~/.local/state/oh-my-moda/deployed.json、/home/ubuntu/Workspace/oh-my-moda/DEPLOYMENTS.md
**Steps:**
1. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-047 SA-104 2>&1 | tail -15`，貼真實輸出（cargo install 可能要幾分鐘，請前景等它跑完）。
2. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh --status`，貼真實輸出。
3. FAIL 時：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh --rollback`，再把錯誤輸出寫成 `/home/ubuntu/Workspace/oh-my-moda/handoff/DEPLOY-main-0401f0d-deploy-fail.md` 交 lead（`herdr agent prompt wD:pT "請執行 <該檔絕對路徑>"`）。
**Notes:** 不要載入任何 skill；不 prompt 自己；結果一行通知 lead（wD:pT），不用通知 coordinator（§4.1 B.8）。
