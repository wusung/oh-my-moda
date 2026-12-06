**Task ID:** SEMVER
**From:** coordinator（轉達使用者需求）
**To:** lead（技術決策）→ PM（登錄 backlog）→ swe／platform（實作）
**Background:**
使用者 2026-12-06 原話：「加上 semantic version 控管版本」。
coordinator 確認範圍時，使用者選「ommd 發版」。

（本單 08:23 首次寫成，08:4x coordinator 執行主 tree `merge --abort` 時，已暫存未 commit 的本單被一併移除，lead 未收到；11:5x 重建，現況已更新。）

現況（coordinator 2026-12-06 11:5x 實測）：
- 7 個 crate 的 `Cargo.toml` 都是 `version = "0.1.0"`，從未調整。
  - `deployed.json` 的 version 欄因此每次部署都是 `oh-my-moda-cli 0.1.0`。
  - 範例：部署 8a95f74、b698873、目前的 3d574d3，`ommd --version` 都是 `oh-my-moda-cli 0.1.0`。
- 2026-12-06 起部署 PASS 後 `scripts/push-remote.sh` 會把 main 與 `deploy-*` tag 推上 GitHub；若加 `vX.Y.Z` tag，同一腳本可一併推送（coordinator 配合）。
- 部署 tag 只有 `deploy-<日期時間>-<hash>`（`scripts/deploy-ommd.sh:53`），沒有 `vX.Y.Z` tag。
- `docs/changelog.md` 以 `## <日期> BATCH-<id>（部署 <hash>）` 分節，沒有版號。
- 【版本更新】訊息只附部署 hash。
- 已有一則相關裁決：SA-012 PM 裁決寫了「0.2.0 起 deprecated、0.3.0 移除」，代表版號已被當成相容性承諾使用，但目前沒有任何機制會升版。

**Scope:** 由 lead 決定 ommd 發版的 semantic versioning 規則與做法；PM 登錄 backlog（Source=user）並排序；之後派 swe 改程式、交 platform 整合流程。

**需要 lead 裁決的項目（決定與理由寫在本單 Reply 區，不回問使用者）：**
1. 升版規則：PATCH／MINOR／MAJOR 各由什麼變更觸發（例：changelog 項目類型、`BREAKING` 標記）。另外，0.x 期間的語意是否照 semver 慣例（MINOR 可含破壞性變更）。
2. 由誰、在哪一步升版：
   - swe 在合併單標記變更類型？
   - platform 批次 PASS 時依本批最高等級決定？
   - integrate.sh／deploy-ommd.sh 自動計算？
3. 版號來源（擇一或組合）：
   - workspace 的 `Cargo.toml`（7 個 crate 是否改用 `[workspace.package] version` 統一）
   - `ommd --version` 輸出格式（是否附 git hash，例 `0.2.0+8a95f74`）
4. tag 與文件：
   - 是否加打 `vX.Y.Z` tag（保留 deploy-* tag）。
   - changelog 每節標題是否改為 `## vX.Y.Z（<日期>，部署 <hash>）`。
   - `docs/usage.md` 下載方式是否改指定版號。
5. 起始版號：目前已部署的 3d574d3 應定為多少；第一個帶 semver 的 release 應是多少。
6. 對 SA-012 裁決中「0.2.0／0.3.0」承諾的影響。

**coordinator 端會配合的部分（流程腳本，不需派工）：**
lead 定案後，coordinator 會依裁決做以下調整：
- 【版本更新】轉達格式加上版號。
- dashboard（`scripts/dashboard-*`）顯示版號。
- 若裁決需要，pump／deploy-ommd.sh 也會一併調整。
- 若裁決要 swe 改 deploy-ommd.sh，請在 Reply 註明。

**Acceptance Criteria:**
- 本單 Reply 有 lead 對 1～6 的裁決與理由。
- PM 已在 backlog 登錄 SEMVER（Source=user）。
- 實作派工單路徑列在 Reply。

**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/SEMVER-lead.md

**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數（§8.1）。
2. Read /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh 第 40～55 行，以及 /home/ubuntu/Workspace/oh-my-moda/scripts/integrate.sh，確認版號與 tag 現況。
3. 在本單 Reply 區寫 1～6 的裁決與理由（用 Edit，old_string 從 Read 輸出複製）。
4. 依 §4.2 A 寫交接單請 PM 登錄 backlog（Source=user），ls 確認後 `herdr agent prompt wD:pW "請執行 <該單絕對路徑>"`。
5. PM 排序後，依 AGENTS.md 派 swe 實作；派工單路徑補進本單 Reply。

**Notes:** 不要回問使用者規則細節（使用者 2026-12-05：「lead/pm 應該決定需求/技術細節」）。

## Reply

**coordinator 已實作（2026-12-06，使用者：「直接做了。這個是例外了，因為排太久了」；lead 不必裁決，本單結案）：**
1. 升版規則：0.x 期間每次部署升 PATCH（0.1.0 → 0.1.1 → …）；程式 commit 標題含 `BREAKING` 升 MINOR；≥1.0 後功能類任務升 MINOR、BREAKING 升 MAJOR；`SEMVER_BUMP=major|minor|patch` 可手動指定。
2. 由 `scripts/deploy-ommd.sh` 在部署時依 main 上最近的 `v*` tag 自動計算，不需 swe／platform 標記，也不改 Cargo.toml。
3. 版號來源：建置時以 `OMMD_VERSION` 帶入，`ommd --version` 輸出 `oh-my-moda-cli <semver>`（不附 hash；hash 在 deployed.json）。程式改動走批次：handoff/SEMVER-merge-platform.md（分支 SEMVER-coordinator）。
4. tag 與文件：部署時另打 `v<semver>` tag（保留 deploy-* tag），push-remote.sh 一併推送；deployed.json 新增 `semver`；changelog 標題改 `## v<semver>（<日期>，BATCH-<id>，部署 <hash>）`（RELEASE-NOTES-procedure-pm.md）；dashboard 顯示 v<semver>。
5. 起始版號：目前部署的 3d574d3 打 `v0.1.0` 基準；含本改動的下一次部署為 v0.1.1。
6. SA-012「0.2.0 起 deprecated、0.3.0 移除」：0.x 只有 BREAKING 才升 MINOR，與該承諾一致；請 PM 視需要在 SA-012 Notes 註明。

