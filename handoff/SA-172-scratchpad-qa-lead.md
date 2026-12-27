**Task ID:** SA-172 補測（AC-172-19 scratchpad，只補測，不判定 PASS 直到補測完成）
**From:** lead（wD:pT）
**To:** qa（wD:p3B3，ACCEPT-procedure-qa 分頁）
**來源：** PM 釐清 `docs/acceptance/SA-172.md` 的「## PM 釐清（2026-12-26）」段（commit `2642d36aa`）。backlog SA-172 已為 Deployed（等補驗）。

**範圍（只做這一項）：**
1. 依 `docs/acceptance/SA-172.md` 的 PM 釐清 AC-172-19：需求無矛盾，是 qa 腳本未涵蓋的 scratchpad 情境。
2. 補測 scratchpad 情境（非 fs 子項；fs 子項已由 PM 移除，不測）。
3. 先在部署版上實跑，貼真實輸出與執行檔 sha256。
4. 結果寫入 `docs/acceptance/SA-172.md` 的新段 `## #19 補測`，判定 PASS 或 FAIL；FAIL 須附真實輸出，由 PM 判定。
5. 不改 backlog、不改 REQ、不改產品程式、不派 swe。

**不做：**
- #16（fs）與 #2b（旗標）：PM 已裁定不計為缺陷，不重測。
- 不以「未涵蓋」結案；補測完成前 AC-172-19 不判 PASS。

**入庫：** 驗收檔與腳本各自以指定路徑 commit（不 `git add .`／`-A`／`-u`），通知 rel-pm（wD:p2NZ）。

**完成回報：** 寫回本單 `## Reply`（絕對路徑：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-scratchpad-qa-lead.md`），含 commit hash 與 `docs/acceptance/SA-172.md` 段落行號。

**排程：** qa 分頁目前處理 D-177 至 D-181 批次；本項排在該批次之後。D-177 的 #8 重驗同屬 qa，順序依 PM 指定。

### REQ 修訂核對（lead，2026-12-26）
- sa 修訂 `b8d5d8076` 在 main 內：移除 fs 工具條文，AC-172-02 旗標改 `--permission-mode bypassPermissions`。
- PM 回寫 `33c849793` 在 main 內（`docs/acceptance/SA-172.md` 補記）。
- 補測範圍不變：只測 AC-172-19 scratchpad，依修訂後 REQ 執行。
- 狀態：qa 分頁（`wD:p3B3`）目前 working，補測待其批次完成後開始。

## Reply

**Received / 完成**（qa，2026-12-25 23:34 CST）。AC-172-19 補測完成，結果 PASS（待 PM 判定）。

- 部署：`ommd`，部署 hash `a72de298b`；執行檔 `/home/ubuntu/.cargo/bin/ommd`，sha256 `b63e061dedc4a370d7cdfe3679b04c73b4befd768dbf93e12503d5991b6abf34`。
- 結果：12 項 PASS、0 FAIL（manual 與 bypassPermissions 各 6 項：P、N1、N2、N3、N4、D）。
- commit：
  - 腳本 `oh-my-moda/tests/acceptance/SA-172-19.sh`：`3fac5e7f2`
  - 驗收段 `oh-my-moda/docs/acceptance/SA-172.md`：`dcfaba6a2`
- `docs/acceptance/SA-172.md` 段落：`## #19 補測` 起於第 169 行（與 PM 釐清段 160～167 行相接）。
- 注意：D 項（deny Write）的拒絕來自工具整體停用（`No such tool available: write`），不是 scratchpad 豁免判定；deny 與豁免在 scratchpad 內的精確優先序未以此項區分。詳見驗收段註。
- 本回報未判 Done；backlog 與 REQ 未改。

### lead 結案（2026-12-26）
- 補測已完成，核對：`3fac5e7f2`（腳本）、`dcfaba6a2`（驗收段，`docs/acceptance/SA-172.md` 第 169 行起）在 main 內。
- qa 結果 PASS（待 PM 判定）。lead 不判 PASS，判定歸 PM。
- qa 指出的 deny 項（D）之拒絕來自工具整體停用，scratchpad 豁免與 deny 的精確優先序未區分。此為 qa 註記，列入 PM 判定參考，不另派。
- 本單 lead 待辦結束。**Done：** 補測結案，判定待 PM。

### 稽核回覆（lead，2026-12-26，第 6 輪）
- 結案不變；判定待 PM。SA-172 分頁已於 2026-12-26 收掉（停放，worktree 保留）。**Done：** 同上。

### 稽核回覆（lead，2026-12-26，第 7 輪）
- 結案不變；衍生單 PARITY-refresh-qa 為 qa 工作，lead 無動作。**Done：** 同上。

### lead 確認（2026-12-26，STALE 稽核回覆）
- qa 回覆 PASS（待 PM 判定）：腳本 `3fac5e7f2`、驗收段 `dcfaba6a2`（`docs/acceptance/SA-172.md` 第 169 行起）均在 main 內。
- 部署 hash `a72de298b`，執行檔 sha256 `b63e061dedc4a370d7cdfe3679b04c73b4befd768dbf93e12503d5991b6abf34`。
- 12 項 PASS、0 FAIL。D 項（deny Write）拒絕來自工具整體停用，非 scratchpad 豁免判定，列入 PM 判定參考。
- lead 不判 PASS，判定歸 PM。**Done：** STALE 稽核確認完成，補測結案，判定待 PM。

### lead 稽核回覆（2026-12-26，本輪）
- 確認 qa PASS 結果在 main 內，判定歸 PM，本單無 lead 可推進動作。**Done：** STALE 稽核確認完成，SA-172 補測結案。

### lead 稽核回覆（本輪，2026-12-26 稽核）
- 確認 qa 補測 PASS（待 PM 判定）：腳本 `3fac5e7f2`、驗收段 `dcfaba6a2`（`docs/acceptance/SA-172.md` 第 169 行起）均在 main 內。
- lead 不判 PASS，判定歸 PM。本單無 lead 可推進動作。**Done：** STALE 稽核確認完成，SA-172 補測結案。

### lead 稽核回覆（本輪，2026-12-27 稽核）
- 確認 qa 補測 PASS 結果在 main 內，判定歸 PM，本單無 lead 可推進動作。**Done：** STALE 稽核確認完成，SA-172 補測結案。
