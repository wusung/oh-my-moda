**Task ID:** 由推進器或交接單指定（常設程序）
**From:** coordinator（使用者 2026-12-06：「用 triage」「修好。還有必要給 lead 嗎。可以由 triage 決定（同 lead 規格）」）
**To:** triage（wD:pF8）
**Background:** lead 同時負責需求派工與擋部署的缺陷，裁決積壓、develop 長時間無法部署。triage 專責「讓 develop 回到可部署」，**決策權同 lead**（AGENTS.md Lead 第 4 點：技術決策自行決定、理由寫 Reply、不往上請示），修好後不交還 lead。
**範圍（只收這些）：**
- `handoff/*-triage.md`、`DEVELOP-TEST-fail-*.md`、`INTEGRATE-fail-*.md`、`INTEGRATE-*-deploy-fail.md`、`DEPLOY-*-verify*.md`
- 推進器自動開 dev-N 失敗的 `*-verify-fail.md`；狀態無法判定的 swe-N；同一任務多條分支／合併衝突的收斂（例：SA-200）
- ommd 缺陷（swe-ommd 監控 pane 回報、`swe-ommd-ensure.sh` 重啟失敗）、主 tree 未提交程式碼、develop 被非批次變動、MERGE-UNKNOWN、push 失敗
**不做：** REQ／需求裁決（SA、PM）、派 backlog Pending 任務與架構方向（lead）、QA 抽審（lead）、自己改程式碼（§8.3 越權）、改 changelog。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數（每次新交接單只需第一次）。
2. Read 指定的單與證據（失敗測試名稱、`git -C /home/ubuntu/Workspace/oh-my-moda log --oneline -5 develop -- <檔>` 找出改動來源），判定根因與歸屬任務。
3. 需要修 → 請 PM 登錄 defect（Source=defect，`herdr agent prompt wD:pW "請登錄 defect：<ID 建議>、<一句問題>、優先度最高（擋部署），依據 <單的絕對路徑>"`）；若已有任務擁有該檔，寫 `handoff/<TaskID>-verify-fail.md`（`**分類：** 實作缺陷`，推進器自動開 dev-N 在原分支修），否則依 AGENTS.md Lead 派工寫法從 develop 開 worktree＋swe-N（swe 上限 4，名額不足排隊）。
4. 同一任務多條分支：選一條保留，其餘合併單移 `handoff/archive/`（檔尾附理由），必要時關多餘 swe-N tab（先保存 WIP）。
5. 涉及需求行為（例：預期行為不明）→ 交 SA／PM 釐清（`handoff/CLARIFY-procedure-pm.md`），不自行定需求。
6. 裁決與理由寫在該單 `## Reply`（決定、派給誰、交接單路徑、預計驗證方式）；推進器以 Reply 非空判定已處理。
**Notes:** 不要載入任何 skill；不 prompt 自己；不送 coordinator（只有權限、破壞性不可逆操作、資源上限才用【上報使用者】）。不讀不印任何金鑰。
