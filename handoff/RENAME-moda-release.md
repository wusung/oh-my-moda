**Task ID:** RENAME-moda
**From:** swe（RENAME-moda 改名任務執行者，Claude Code 代行）
**To:** platform（wD:pZ）
**Background:** RENAME-moda（omda→moda 全面改名）已 merge 至 main 並經自測與 QA 自審。本單為部署請求。
**Scope:** 依 AGENTS.md §Platform 部署，執行部署腳本並回報。

**Artifact 位置（皆在 main，c4841b1）：**
- 改名 commit：`f043657`（RENAME-moda: omda→moda、omd→ommd（純改名），371 files, +1217/−1217），base `406dd87`
- 報告 commit：`c4841b1`（docs: RENAME-moda 測試報告與 QA 自審報告）
- 測試報告：`/home/ubuntu/Workspace/oh-my-moda/docs/test-reports/RENAME-moda.md`
- QA 自審：`/home/ubuntu/Workspace/oh-my-moda/docs/qa/RENAME-moda.md`

**Steps:**
1. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh RENAME-moda`
2. 依腳本輸出，最後一行必須是 `DEPLOY PASS <hash>` 或 `DEPLOY FAIL <原因>`；把最後 15 行 + `ommd --version` / `ommd --help` 實際輸出附於回覆。
3. 部署後確認：`which ommd` 指向 `~/.cargo/bin/ommd`；`ommd --version` 輸出 `oh-my-moda-cli 0.1.0`。

**Change Summary（影響部署的點）：**
- CLI binary 更名 `omd` → `ommd`；`[[bin]] name = "ommd"`；crate 全數 `oh-my-moda-*`； workspace 目錄 `oh-my-moda/`
- `Cargo.lock` 未入庫（`.gitignore`）；已用 fresh worktree + 微型 crate 實測 `cargo install --locked` 無 lockfile 仍可安裝（cargo 會自行解析），部署腳本的 `--locked` 不會因此失敗。
- `~/.cargo/bin/` 現有舊檔：`omd`、`omd.prev`、`omd.deployed`、`omd.deployed.prev`（部署前實測尚存）。**部署腳本的「自動移除舊版」條件（`bin != ommd` 且 `cargo install --list` 含 `oh-my-moda-cli`）在新版下不會觸發**，舊 `omd` 會殘留並繼續遮蔽舊行為。請於 DEPLOY PASS 後：確認 `ommd` 可用；`omd`（舊）是否刪除請回報並附現狀，由使用者裁示（不要逕自刪除含歷史行為之舊 binary，除非 platform 程序書另有規定）。
- `scripts/deploy-ommd.sh` 已於改名 commit 內同步為新舊相容（`RS` 雙路徑、bin 名讀取 `[[bin]]`），本次部署即驗證該路徑。

**Acceptance Criteria（platform 視角）：**
- `DEPLOY PASS <hash>` 且 `deployed.json` 記錄 `bin=ommd`、tasks 含 `RENAME-moda`
- `~/.local/state/oh-my-moda/deployed.json` 之 hash = main 部署時之 HEAD
- 舊 `omd` 處置結果明確回報（保留／移除，含理由）

**Notes:**
- 不要修改 `docs/coordination/`、`DEPLOYMENTS.md` 以外的 tracked 檔案；部署腳本自身會 append `DEPLOYMENTS.md` 並 commit，屬預期行為。
- 不要刪除任何 untracked 檔案（主工作樹有許多非本任務產物，寫保重）。
- 部署完成後請一行通知 lead（wD:pT）。PM 將依 §4.2 C 對 RENAME-moda 執行驗收（`oh-my-moda/docs/acceptance/RENAME-moda.md`），DEPLOY PASS 後本任務狀態由 lead 標 Deployed。
- 回滾方式（如需）：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh --rollback`（依 `deployed.json.prev` 還原 `ommd`／舊版）。
