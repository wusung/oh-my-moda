*** Begin File ***
**Task ID:** DEPLOY-SA-020b
**From:** lead (wD:pT)
**To:** platform
**Assignee:** platform (wD:pZ)
**Background:** 專案已在 main (hash 607ecf3) 完成 SA-020b 的所有測試與 QA，需將此變更正式發布。現有 repository 無 ci/、infra/、deploy 腳本或 runbook，且 `ommd` 未安裝於 PATH。為提供可重現且可追溯的部署流程，定義以下步驟。

**Deploy Definition:**
1. **建立基線標籤**：在 `main` 上打上基線標籤，以日期與任務 ID 為後綴，範例：
   ```bash
   git -C /home/ubuntu/Workspace/oh-my-moda tag -a baseline-$(date -u +%Y-%m-%d)-SA-020b -m "Baseline for SA-020b deployment"
   git -C /home/ubuntu/Workspace/oh-my-moda push origin baseline-$(date -u +%Y-%m-%d)-SA-020b
   ```
   此標籤保留當前 `main` (607ecf3) 的完整快照，作為未來回溯基線。
2. **建置發行版**：使用 release profile 編譯 CLI，並安裝至使用者本地 cargo bin 目錄。
   ```bash
   cargo -C /home/ubuntu/Workspace/oh-my-moda build --release -p oh-my-moda-cli
   cargo -C /home/ubuntu/Workspace/oh-my-moda install --path oh-my-moda/crates/oh-my-moda-cli
   ```
   - `--release` 產生最佳化二進位檔案。
   - `cargo install` 會將 `ommd` 可執行檔放入 `$HOME/.cargo/bin`，確保 `ommd` 可於 PATH 使用（若未在 PATH，可手動加入 `export PATH="$HOME/.cargo/bin:$PATH"`）。
3. **驗證安裝**：確認 `ommd` 可執行且版本正確。
   ```bash
   which ommd || echo "ommd not found in PATH"
   ommd --version
   ```
   若未找到，提示使用者將 `$HOME/.cargo/bin` 加入 PATH。
4. **紀錄部署資訊**：在專案根目錄新增 `DEPLOYMENTS.md`（若不存在）並寫入本次部署條目，包含：
   - 日期（UTC）
   - 基線標籤名稱
   - 主 commit hash (607ecf3)
   - `ommd` 版本（由 `ommd --version` 取得）
   ```markdown
   ## 2026-12-02
   - Tag: baseline-2026-12-02-SA-020b
   - Commit: 607ecf3
   - ommd version: $(ommd --version)
   ```
   用 `git -C /home/ubuntu/Workspace/oh-my-moda add DEPLOYMENTS.md && git commit -m "Record SA-020b deployment"` 提交。
5. **推送變更**：將 `DEPLOYMENTS.md`（如有）與新標籤推送至遠端。
   ```bash
   git -C /home/ubuntu/Workspace/oh-my-mda push origin main
   ```

**Acceptance Criteria:**
- 基線標籤已在遠端建立且指向 `607ecf3`。
- `ommd` 已成功編譯並安裝，`which ommd` 回傳路徑，`ommd --version` 無錯誤。
- `DEPLOYMENTS.md` 中新增本次部署紀錄，已 commit 並 push。
- 所有步驟完成後，回報 `Result: DONE`，並附上基線標籤名稱與所用的 `ommd` 版本號。

**Artifact Location:** handoff/DEPLOY-definition.md
*** End File ***