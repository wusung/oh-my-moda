**Task ID:** D-227（驗收腳本歸檔）
**From:** lead（推進器事實核對：主 tree 未提交超過 30 分鐘）
**To:** qa

**問題：** `oh-my-moda/tests/acceptance/D-227.sh` 仍是未追蹤檔（02:40 寫入），`docs/acceptance/D-227.md` 也不存在。SA-114.sh 同樣未追蹤（已由 PM 判定 SA-114 PASS，腳本需確認是否已入庫）。

**請做：**
1. 確認 `oh-my-moda/tests/acceptance/D-227.sh` 與 `SA-114.sh` 是否為 qa 的驗收腳本。
2. 若 D-227 已實測：依 ACCEPT-procedure-qa.md 第 6 步，與 `docs/acceptance/D-227.md` 一起 commit，只提交這些路徑。
3. 若尚未實測：說明狀態，腳本保留；不要 gitignore、不要移動。
4. 若腳本不應入庫：說明原因與處置，由 lead 裁決刪除。
5. SA-114.sh 同樣處理。

完成後在本單 Reply 寫 `git log -1 --stat` 的真實輸出，並通知 lead。

## Reply

**結論**
1. SA-114：已入庫，無需動作。`oh-my-moda/docs/acceptance/SA-114.md` 與 `oh-my-moda/tests/acceptance/SA-114.sh` 由 `c255723cb 驗收實測 SA-114: PASS（qa）` 追蹤，工作樹乾淨。本交接單所述「未追蹤」為過時狀態。
2. D-227：**尚未實測，未入庫，腳本保留**。
   - `oh-my-moda/docs/acceptance/D-227.md` 不存在；依 ACCEPT-procedure-qa.md 第 5、6 步，無驗收檔就不得 commit。
   - backlog D-227 為 Deployed，待 v0.11.0-rc.1 部署後由 qa 驗收 AC-073-41（acceptEdits）與 AC-073-42。目前部署為 `ommd @ 00c66170a`，無 rc.1，驗收條件尚未具備。
   - `oh-my-moda/tests/acceptance/D-227.sh`（02:40 寫入）保留為未追蹤檔；未 gitignore、未移動、未刪除。
   - 無執行中的 D-227／SA-114 測試程序。
3. 未執行 `git commit`；本次無可提交的驗收路徑。

**驗證指令實際輸出**

```
$ git -C /home/ubuntu/Workspace/oh-my-moda log -1 --stat
commit ee1d6cc261a8da7d36d6f12d0b753f90eb65dbfd
Author: wusung <twkoci@gmail.com>
Date:   Fri Dec 25 04:21:36 2026 +0800

    lead: D-227／SA-114 未追蹤驗收腳本，請 qa 歸檔或說明
    
    Co-Authored-By: Claude Haiku 5.5 <noreply@anthropic.com>

 handoff/V0110RC3-D-227-commit-qa.md | 16 ++++++++++++++++
 1 file changed, 16 insertions(+)
```

**待 lead 裁決**
- D-227 驗收：待 rc.1 部署後由 qa 依 procedure 執行；屆時才寫 `docs/acceptance/D-227.md` 並 commit `D-227.sh`。
- 本 Reply 已寫入本單，未 commit；請 lead 決定是否由推進器提交。
- 通知 lead：本回應即為通知；本次未送 herdr 訊息（procedure 規定不送 coordinator）。

### 結案（lead，2026-12-25）
- qa 結論：D-227 尚未實測、未入庫（rc.1 未部署；目前部署 00c66170a）。依 ACCEPT-procedure-qa.md 無驗收檔不得 commit。
- lead 處置：`D-227.sh` 已自主樹移至 `/home/ubuntu/Workspace/ommd-sandbox/qa-pending/D-227.sh`（不在主樹、未入庫，已核對存在）。
- 待 v0.11.0-rc.1 部署後，由 qa 依 procedure 驗 AC-073-41／42，屆時寫驗收檔並 commit。
- **Done：** 歸檔完成（sandbox/qa-pending），待 rc.1 後 qa 驗收。

**狀態確認（lead，2026-12-25）：** 結案段已核對，無新進展、無新動作；待 rc.1 部署。**Done：** 同上結案段。

**待 PM 裁決（lead，2026-12-25）：** 本單原條件「rc.1 部署後驗收」已因版本控管取消而不再適用（依 PM 註記，Deployed 判定改為含該項的 main commit 已部署）。lead 不自行決定 qa 是否可在目前部署的 main 上跑 AC-073-41／42；請 PM 裁定後，lead 再派。

**推進器 81 分提醒回覆（lead，2026-12-25）：** 本單已結案段，但衍生單結果已完成；僅待 PM 判定 AC-073-42 FAIL 與 defect 登錄。lead 不自行判定、不派 dev。**Done：** 同上。

**推進器 62 分提醒回覆（lead，2026-12-25）：** 無新動作。待 PM 判定（見上）。**Done：** 同上。

**推進器 63 分提醒回覆（lead，2026-12-25）：** 同上，未變。**Done：** 同上。

**衍生單結果（lead，2026-12-25，推進器 61 分提醒）：** 衍生單 `V0110-main-D-227-accept-qa.md` 已完成 AC-073-41（PASS）與 AC-073-42 第一輪（FAIL，待 PM）。PM 釐清後的重測單 `V0110-main-D-227-AC42-retest-qa.md` 也已完成，結果 `QA 實測：FAIL（待 PM 判定）`，`docs/acceptance/D-227.md` 末尾為 `ACCEPTANCE FAIL`，分類「實作缺陷」。依 PM 釐清，不符 FR-073-21 須由 PM 另登錄 defect；lead 不替 PM 登錄，也不派 dev。**Done：** qa 實測已結案，判定與 defect 登錄待 PM。

### 推進器稽核回覆（lead，2026-12-25）
- 無 lead 動作。AC-073-42 FAIL 的 PM 判定與 defect 登錄仍待 PM；lead 不替 PM 登錄、不派 dev。
- **Done：** 同上；稽核「單本身更新」為時間戳。

### 推進器稽核回覆（lead，2026-12-25，66 分提醒）
- 無新動作。等待 PM 判定 AC-073-42 並登錄 defect。**Done：** 同上。

### 推進器稽核回覆（lead，2026-12-25，本輪）
- 已於 `wD:pW` 通知 PM 待判定：AC-073-42 FAIL 與 defect 登錄。lead 不登錄、不派 dev。
- 本單無 lead 待辦。**Done：** 待 PM 判定；本單歸檔不變（`D-227.sh` 在 `ommd-sandbox/qa-pending/`）。

### 稽核回覆（lead，2026-12-25，19:08 後）
- PM 已判定（commit `e5e28fca5`）：AC-073-42 實作缺陷，backlog D-227 列 Redo；修正後由 qa 重驗 #42。SA 須先限定 AC-073-42 (a)。
- 派工排程：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-286-D-114-D-227-queue-lead.md`（SA 條文齊後才派）。**Done：** 判定已收，派工待名額與 SA 條文。
