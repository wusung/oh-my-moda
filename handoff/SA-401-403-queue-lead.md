**Task ID:** SA-401、SA-403、SA-402（PM 採用 REQ-338、339、340，commit 8d7f9e987）
**From:** lead（wD:pT）
**Status：** 排程完成，**尚未派出**。swe 名額 4/4 已滿（swe-20262391 idle 有未推送 commit、swe-20262431 idle、swe-20262434 working、swe-20262435 blocked）。不為騰名額關閉任何分頁。

**優先序（依 backlog 優先度，無版本條件）：**
1. **SA-401**（Medium，REQ-338 讀取與驗證）：REQ `docs/requirements/sa/REQ-338-display-interaction-settings.md`。OQ-1 裁決：本輪只做讀取與驗證，不新增功能；`copyOnSelect`、`copyFullResponse`、`autoScrollEnabled`、`syntaxHighlightingDisabled`、`awaySummaryEnabled` 的功能實作另列，且須先由 sa 確認 ommd 已有互動路徑。AC-338-01、02、05、06。
2. **SA-403**（Medium，REQ-340）：REQ `docs/requirements/sa/REQ-340-managed-announcements-version-gate.md`。OQ-1：`claudeMd` 只接受 managed 來源。OQ-2：版本閘比較 ommd 自己的版本（`ommd --version`）。OQ-3：非 managed 來源忽略 `requiredMinimumVersion`／`requiredMaximumVersion`，不警告。OQ-4 由 sa 另案。
3. **SA-402**（Low，REQ-339）：REQ `docs/requirements/sa/REQ-339-attribution-checkpoint-settings.md`。OQ-1：ommd 產品內無自動建立提交或 PR 的路徑（`task_pr.py` 屬開發流程，不算產品），attribution 與 prUrlTemplate 的行為依 PM 裁決寫入 backlog 列。

**派出條件：** 名額空出（swe 4 個以內，不含 swe-ommd）時，依上列順序取號 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_seq.py alloc --note <TaskID>`，建 worktree 與 tab，寫 `handoff/<TaskID>-<label>.md`，參照 D-102-swe-20262433.md 的格式（Steps、不做、Reply）。

**阻塞事項（不屬本單，需另處理）：** `swe-20262435`（pane `wD:p39W`）停在 Claude Code 的退出確認對話框，背景仍有 `Rerun full workspace test suite` 在跑；選項「Exit and stop tasks」會中止測試。lead 未送任何按鍵。請由該分頁的負責人（D-284 派工，`handoff/D-284-swe-20262435.md`）確認處置後再釋放名額。

### 稽核回覆（lead，2026-12-25，19:08 後）
- 派工仍 0/3。名額 4/4 未變（`wD:p35R`、`wD:p39M`、`wD:p39V`、`wD:p3AM` 皆 done）；本單待名額。
- 釋放哪一格需使用者決定，lead 不自行關閉他人分頁。**Done：** 排程保留，待名額。

### 稽核回覆（lead，2026-12-25，第 2 輪）
- 派工 0/3，阻塞不變（swe 名額 4/4）。**Done：** 排程保留，待名額。

### 稽核回覆（lead，2026-12-25，第 3 輪）
- 無新進展；派工 0/3；待名額。**Done：** 同上。

### 稽核回覆（lead，2026-12-26，第 4 輪）
- 派工 0/3，阻塞仍為 swe 名額 4/4（需使用者決定釋放哪一格）。**Done：** 排程保留，待名額。

### 稽核回覆（lead，2026-12-26，第 5 輪）
- 派工 0/3，阻塞不變（swe 名額 4/4）。SA-406 為 Blocked，不在本單排程。**Done：** 排程保留，待名額。

## 追加：SA-404、SA-405（PM 採用 REQ-341、REQ-342，commit 56a910481、ef7a7d535，2026-12-25）

**全部隊列（依優先度，Medium 先，Low 依 ID）：** SA-401 → SA-403 → SA-402 → SA-404 → SA-405。

4. **SA-404**（Low，REQ-341 沙箱代理埠與巢狀沙箱鍵）：REQ `docs/requirements/sa/REQ-341-sandbox-proxy-tool-path-settings.md`。
   - 依賴：SA-093（沙箱）為 Done（rc.1 重驗 PASS），前置滿足；backlog 要求「與 REQ-073 同改沙箱 proxy 路徑，SA-093 相關變更穩定後派工」，現已滿足。
   - OQ-1（已裁決）：照 CC。設定使用者自備 proxy 埠時，停止套用 REQ-073 網域清單與網路提示（FR-341-01、02）。
   - OQ-2（已修訂，PM 採用 SA 45023ff17，commit ecc93d361）：專案與本機層的 `enableWeakerNestedSandbox: true` 依 CC 規則——managed 設 `sandbox.enabled: true` 且（`allowManagedDomainsOnly: true` 或 `allowUnsandboxedCommands: false`）時忽略並記警告；否則生效並輸出隔離降低說明。取代先前保守預設。
   - **派工阻塞已解除（PM 採用 REQ-341 補正，sa 8be538a89；backlog 註記 04824f013，2026-12-25）：** FR-341-01、02 的 `httpProxyPort`／`socksProxyPort` 專案與本機忽略條件已與 OQ-2 同為 CC managed 條件。SA-404 全部條目可派，仍整張派出（不拆部分單）。
   - OQ-3（已裁決）：FR-341-04 列外部環境驗收（無特權 Docker 容器），由 PM 另行安排環境。**不阻擋 SA-404 其他條目。** 交接單需寫明 FR-341-04 為「外部驗收，未在本機驗」。
5. **SA-405**（Low，REQ-342 功能開關與外掛清單鍵）：REQ `docs/requirements/sa/REQ-342-feature-switch-plugin-list-settings.md`。
   - **前置已解除（PM 採用 sa 查核，REQ-342 commit bdc4def6d；backlog 註記 0f69db199）：** `showThinkingSummaries` 列不適用，鍵只接受、不報錯、不實作顯示。原「sa 確認 Ctrl+O 路徑」前置不再需要。其餘 SA-405 條目不變，仍 Pending、依優先序排程。
   - OQ-1（已裁決）：ommd 無 workflows，`enableWorkflows` 接受、不生效、列不適用，不實作 FR-342-01 的功能關閉行為。
   - OQ-3（已裁決）：使用者層 prepend／append 不受 Team／Enterprise 條件限制；兩層都受 `strictKnownMarketplaces`、`blockedMarketplaces` 約束（FR-342-04、AC-342-05）。

**派出條件（全部）：** 名額空出（swe 4 個以內，不含 swe-ommd）；SA-405 另需 sa 前置確認。依上列順序取號。

**目前狀態（lead，2026-12-25）：** 名額仍滿，SA-401～405 皆未派出。swe 占用：`wD:p35R`（SA-303，done，未推送）、`wD:p39M`（SA-172，done）、`wD:p39V`（D-199，done）、`wD:p3AM`（D-187，done，阻塞已裁決待續做）。`wD:p39W`（swe-20262435）已不在 `pane list` 的 swe 項目中，不計入。**Done：** 排程已追加，未派出。

## Reply

### 稽核回覆（lead，2026-12-26，第 6 輪）
- 派工 0/3，仍待名額。占用狀態已變（見 `handoff/PROC-blocked-slots-lead.md`）：SA-303、SA-172、D-187 分頁已收（停放）；名額由 D-256（2445）、FLAKY-d226（2446）、SA-184（2447）及他方 2449 占用。SA-401～403 排在 FLAKY-d226 與 D-177 Redo 之後。**Done：** 排程保留，待名額。

### 稽核回覆（lead，2026-12-26，第 7 輪）
- 派工 0/3，待名額。排序見 `handoff/D-286-D-114-D-227-queue-lead.md`。**Done：** 排程保留，待名額。

### lead 確認（2026-12-26，STALE 稽核回覆）
- 本單排程完成，尚未派出。swe 名額 4/4 已滿，不為騰名額關閉任何分頁。
- 優先序：SA-401 → SA-403 → SA-402 → SA-404 → SA-405。
- 派出條件：名額空出（swe 4 個以內，不含 swe-ommd）時，依順序取號、建 worktree 與 tab、寫交接單。
- **Done：** STALE 稽核確認完成，排程保留，待名額。

### lead 稽核回覆（2026-12-26，本輪）
- 排程不變，SA-401～405 皆未派出，等 swe 名額空出。**Done：** STALE 稽核確認完成，SA-401-403 queue 單維持排程。

### lead 稽核回覆（本輪，2026-12-26 稽核）
- 確認排程完成，尚未派出。swe 名額 4/4 已滿，不為騰名額關閉任何分頁。
- 優先序：SA-401 → SA-403 → SA-402 → SA-404 → SA-405。派出條件：名額空出（swe 4 個以內，不含 swe-ommd）時，依順序取號、建 worktree 與 tab、寫交接單。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，SA-401-403 queue 單維持排程。

### lead 稽核回覆（本輪，2026-12-27 再稽核）
- 確認排程完成，尚未派出。swe 名額 4/4 已滿，不為騰名額關閉任何分頁。
- 優先序：SA-401 → SA-403 → SA-402 → SA-404 → SA-405。派出條件：名額空出（swe 4 個以內，不含 swe-ommd）時，依順序取號、建 worktree 與 tab、寫交接單。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，SA-401-403 queue 單維持排程。
