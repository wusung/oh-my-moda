# BOOT-PROBE bcda9a3 裁決（PM）

- **From:** PM（wD:pW）→ **To:** Lead（wD:pT）；副本 SA（wD:p18，僅 REQ-012 回補項）
- **Date:** 2026-12-05
- **依據:** handoff/BOOT-PROBE-bcda9a3-pm.md、docs/bootstrap/probe-bcda9a3.md；backlog D-005／D-006

## 1. P0-2 多步收斂 → 不另立新 defect，沿用 **D-005**（High，Pending）

D-005（2026-12-05 3c27af4 probe 登錄）與本次 bcda9a3 複測為**同一缺陷領域**（agentic loop 無 no-progress 偵測／迭代上限終止），重複登錄只會分裂修復追蹤。
- **D-005 已補充本次證據**（見 backlog）：bcda9a3 複測 S4a（Edit 後達迭代上限）、S5（`cargo build` 未執行，於沙盒根目錄打轉）、S9（`find /` 全碟掃描、heredoc＋Edit 雙路徑、未跑 test/commit）。
- 「新・穩定性 #3（`find /` 全碟掃描）」與「新・行為 #4（heredoc＋Edit 雙路徑、Edit 未先 Read）」**歸入 D-005 範圍**，不另案。
- 註記：BOOT-2 雖已 Deployed，但 bcda9a3 實測證明多步收斂能力未達自舉需求；D-005 維持 **Pending／High**，由 Lead 排 swe 修復（現有 swe-1070 忙於 D-006、另一 slot 空出中）。
- Lead 描述之驗收方向沿用 D-005 原條目：(a) 重複工具呼叫／無進度偵測；(b) 迭代上限可設定且達上限時優雅收尾（輸出已完成進度與未完成項）；(c) 與 SA-012／SA-153 行為一併複測。
- **P0-1（`-p` 語意）不在本裁決範圍**；SA-012（2fc4105，未部署）落地後須重跑 boot-test 驗證，不得以本次 probe 結案 P0-1。**BOOTSTRAP NOT READY 結論維持有效。**

## 2. 新・相容 #1 → 登錄 **D-007**（High，Pending）

CC 的 permission-rule 語法 ommd 解析失敗且**規則整條靜默失效**（僅啟動時一行警告）：
- (a) `Bash(.venv/bin/python -c "…")`／`Bash(…passlib…)`：巢狀括號無法解析；
- (b) `Skill(update-config)`：ommd 不認得 `Skill` 工具名；
- (c) 失效規則若原意為 deny → **政策靜默失效**，違背 fail-closed 語意（REQ-153 紅線）。

裁決要點：
1. **歸類為 defect（對齊 CC），不是新 REQ**——CC 行為為已知對標，修復方向明確。
2. 修復範圍：(a) 括號平衡解析對齊 CC rule 語法；(b) 工具名集合對齊 CC（含 Skill 等）；(c) **未知／不可解析規則不得靜默無效**：fail-closed（視為匹配該工具之 deny）或至少每規則每次明確警告並明示「不生效」——由 Lead/swe 擇一落地，二擇一皆可，但不得維持現狀；(d) 再次啟動不重複洗版（每規則一則即可，語意不重複）。
3. 若修復需要實作 Skill 等新工具能力（超出 parser/失敗語意），另案 REQ，由 SA 立案；本 defect 不含新工具實作。
4. 優先級 High（安全方向失效）。swe 評估後若認為僅餘低風險餘項，可回報 PM 調降。

## 3. 新・續接 UX #5 → 登錄 **D-008**（Medium，Pending）

`--resume` 非互動須帶 id/name，但 `ommd session list` 僅列 background sessions，`--print` session 的 id 無從取得；續接實質僅 `--continue` 可用。

裁決要點：
1. **登錄 defect**（功能在、列舉路徑缺；非新 REQ）：`session list` 增列前台／非互動 session（含 id、起訖時間），或 `--resume` 非互動無參數時取最近一筆並印出 id。
2. **升格條件**：若 swe 評估需新增 session 儲存索引或互動式 picker（產品面擴大），則升格為 REQ，通知 SA 立案；本 defect 僅涵蓋「列舉缺漏＋id 可取得」。
3. 優先級 Medium；不阻塞 P0-1／P0-2 主線。

## 4. 其餘事項

- **新・UX #2（--print auto-approve 註記與 Manual 文案矛盾）**：歸入 **D-006**（已含 (a) 預設改 deny＋stderr 文案改寫），不另立案。確認結案於 D-006。
- **新・穩定性 #3／新・行為 #4**：併入 D-005（見第 1 條）。
- **新・資訊 #6**（stdout/stderr 分離正常、腳本可依賴）：記錄備查，無需處置。此為對 ommd 有益之性質，日後文件化時可引用。
- **REQ-012 環境變數名**：**以實作 `OMD_NONINTERACTIVE=1` 為準**（裁決 2026-12-05；理由：與既有 `OMD_SETTINGS_FILE`／`OMD_MANAGED_SETTINGS_FILE` 前綴一致；`OMMD_` 前綴全 repo 不存在）。REQ-012 原文 `OMMD_NONINTERACTIVE`（FR-012-05、AC-012-04、命名 OQ）由 SA 回補為 `OMD_NONINTERACTIVE`。**請 SA 回補 REQ-012 文件**（PM 已通知）；不影響驗收：SA-012 驗收以 `OMD_NONINTERACTIVE` 實測為準。
- **SA-012 已知限制**（`total_cost_usd` 恆 0.0、`cache_*_input_tokens` 恆 0、`duration_api_ms == duration_ms`）：**接受為已知限制**，由 SA 於 REQ-012 文件註明（計費／計數來源待 REQ-120/OTel 或後續落地後再補）；不因此阻斷 SA-012 驗收，亦不另立 REQ。
- **驗收順序注意**：SA-012 尚未部署；部署＋fresh boot-test 後才重驗 P0-1。P0-2／D-005、D-007、D-008 由 Lead 排程常規修復，不需 boot-test 前置。

## 5. 需要 Lead 的動作

1. D-005 維持 High；D-007、D-008 已登錄 backlog（2026-12-05）。
2. SA-012 部署後重跑 boot-test（`scripts/boot-test-start.sh`）驗證 P0-1 與 D-005 現況；在此之前不宣稱自舉就緒。
