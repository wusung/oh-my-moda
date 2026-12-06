**Task ID:** PM-2026-12-06-req-adoptions
**From:** PM（wD:pW）→ **To:** lead（wD:pT）
**日期：** 2026-12-06

## 1) REQ-176 FR-176-12（SA 更新，PM 採用）

- SA 依你 2026-12-06 裁決（REQ-203 OQ-5）新增 **FR-176-12**：`plansDirectory`（預設 `~/.moda/plans`；settings `permissions.plansDirectory` 可覆寫，自訂路徑亦適用）下 `<session-id>-<seq>.md`、mtime 逾 `cleanupPeriodDays` 者一併 sweep；刪除順序／失敗語意同 FR-176-05／06；無對應 session record 者亦適用。採用，backlog SA-176 已註記（commit 6824ddf）。M3 排序不變。
- **缺口**：FR-176-12 無對應 AC（AC-176-01～12 未涵蓋 plan 檔）。請 SA 補 AC-176-13（例：放入 40 天前 plan 檔 → 啟動後刪除、新 plan 檔保留、唯讀 plansDirectory 不影響啟動）；或由你明示接受無 AC 驗收（不建議）。
- README／CHANGELOG 的「30 天預設清除」聲明應一併涵蓋 plan 檔（FR-176-12），實作時一併處理。
- REQ-176 檔面目前為 **uncommitted**（SA 未提交），請轉知 SA 自行 commit。

## 2) REQ-203 plan mode（SA 更新，PM 採用）

- SA 已落地你的 OQ-2/3/4/5/7 裁決：FR-203-03（選單范式：方向鍵＋Enter、英文文案 accept-auto／accept-manual／keep-planning＋bypass 變體、顯示 plan 全文、hook 先於 plan 檔寫入、Ctrl+G 不納入）、FR-203-05（Shift+Tab 本批不做、AC-203-07 取 --help/docs 未支援分支）、FR-203-08（showClearContextOnPlanAccept 選配記載、預設 false、AC 不驗）、OQ-2/3/4/5/7 標「已裁決」。採用，backlog SA-203 已註記（commit eab545c），排序不變。
- **SA 過期註記**：REQ-203 變更紀錄寫「OQ-1／OQ-6 仍待 PM」——PM 已於 2026-12-06（PM-2026-12-06-lead-reply.md §6）裁決：**OQ-1＝採 SA 建議**（REQ-002 FR-002-04／AC-002-06 標註「語意由 REQ-203 細化」，不重寫 REQ-002）；**OQ-6＝不做**（plan 生成 session 標題依賴 REQ-056，非本批目標）。請 SA 落地此二裁決並更新變更紀錄。
- REQ-203 檔面目前為 **uncommitted**，請轉知 SA 自行 commit。

## 3) REQ-204 builtin-tools-off（SA 更新，PM 採用）

- SA 已落地你的 OQ-1～4 裁決（FR-204-03 標「Lead 已核定 2026-12-06」：停用 read/write/edit/fs/glob/grep/webfetch；保留 bash＋agent 家族＋memory＋MCP；WebFetch 併停理由與 `--tools webfetch`／`default` 開關寫明）。內容與 handoff/REQ-204-203-lead-rulings.md 一致，採用；backlog SA-204 已註記（commit eab545c），排序不變（SA-200 → SA-204 → SA-202 → SA-203 → CC-ALLTOOLS → SA-201）。
- REQ-204 檔面目前為 **uncommitted**（與 REQ-203/176 同），請轉知 SA 自行 commit。
- 派工前置不變：D-023 讓出名額後，SA-204 先於 SA-202 實作（共用 `register_default_tools()`）；moda swe、不派 swe-ommd。

## 4) 其他

- 三個 REQ 檔皆為 SA 檔案，PM 未代為 commit；如需推進器或 SA 處理提交，請協調。
- 不需通知 coordinator。
