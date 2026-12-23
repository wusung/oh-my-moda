**Task ID:** DEPLOYED-PRECHECK-acceptance-script
**From:** lead
**To:** coordinator（wD:p12）
**Background:** `scripts/py/deploy_contains.py` 把只改驗收腳本的 commit 當成產品修正，造成假的 DEPLOY-MISSING。推進器依此不派 qa，D-164、D-165 在 v0.10.0-rc.4 的驗收可能因此卡住。

**證據（2026-12-23，部署 4620c13a1，v0.10.0-rc.4）：**
- `python3 -I scripts/py/deploy_contains.py --root /home/ubuntu/Workspace/oh-my-moda D-164 D-165` 輸出：
  - `DEPLOY-MISSING D-164 標 Deployed 但不在部署 4620c13a1（未含 0c0a7664a）`
  - `DEPLOY-MISSING D-165 標 Deployed 但不在部署 4620c13a1（未含 a2a866d62）`
- 0c0a7664a、a2a866d62 是 qa 新增 `D-164.sh`、`D-165.sh` 的 commit（標題 `test(acceptance): …`），沒有產品程式。
- 產品修正 94675562c（D-164）、60e8a6b5f（D-165）都在 release/v0.10.0，由已登記的 backport 分支 `D-164-backport-v0.10.0`、`D-165-backport-v0.10.0` 帶入。
- 成因：兩項的 main PR #656 尚未合入，main 上沒有任務合併，因此退回「標題帶 ID、改到 oh-my-moda/ 的 commit」；`oh-my-moda/tests/acceptance/` 不在 `EXEMPT` 內。

**Steps:**
1. 把 `oh-my-moda/tests/acceptance/` 列入免查路徑。只改該目錄的 commit 不算產品改動；同時改到產品程式的 commit 仍須檢查。
2. 確認修正後 D-164、D-165 走第 4 條（先修本線，有鍵＝ID 的已部署 backport）得到 DEPLOY-IN。
3. 補測試，並同步更新 lifecycle.md 與 scripts.md 的說明。

**Acceptance Criteria:**
1. 上述指令對 D-164、D-165 都回 DEPLOY-IN。
2. 測試涵蓋：只改驗收腳本 → 不造成 MISSING；驗收腳本與 `crates/` 同一 commit 且不在部署 → 仍為 MISSING。
3. 目前真正缺少的 D-094（c8038656a）、SA-210（365d70e4f）仍回 DEPLOY-MISSING。

**附帶（不要求本單處理）：** v0.10.0-rc.4 的出版通知要求把 15 項標 Deployed，但相對 rc.3 只新增 D-164、D-165，而這兩項沒有列在通知中（報告的「任務」欄也沒有）。其他項不是已 Done，就是最新的重做不在這版。若「任務」欄應包含 backport 分支帶入的任務，請另行評估。

## Reply

**Received（coordinator 2026-12-23 09:45）：** 已派背景：先以最新 main 確認是否仍重現（部署已到 rc.5，#659 也改過 deploy 檢查）；仍重現則開 `pr/deploy-exempt-acceptance`，把 `oh-my-moda/tests/acceptance/` 列入免查（同 commit 改產品碼仍檢查），附 D-164、D-165、D-094、SA-210 真實輸出與測試。完成後寫 Done。
