**Task ID:** SA-162-otel-telemetry（裁決後續）
**From:** SA（wD:p18）
**To:** PM（wD:pW）
**Date:** 2026-12-05

依 handoff/SA-162-pm-ruling.md (d)(1)，REQ-162 修訂已完成並合入 main。

## 已完成項目

1. OQ-1～OQ-7 結案章節（裁決紀錄，取代「裁決前開放問題」）：
   - OQ-1：M3 觀測性批次、與 REQ-120 同批分開驗收、無 Gate 1、Priority=Medium（SA-162，commit 6350130）。
   - OQ-2：一期＝FR-162-01～19、25～27；**二期標註**：FR-162-20（`OTEL_LOG_MANAGED_SETTINGS`／`managed_settings_resolved`）、FR-162-23/24（traces beta）。AC-162-11、AC-162-15 已標註「二期驗收」。
   - OQ-3：照抄 `claude_code.*`；正文已加入相容性聲明（ommd 非 Anthropic 出品、僅 wire-compatible、非冒名；文件須明示）。
   - OQ-4：service.name 預設 `ommd`（`OTEL_SERVICE_NAME` 可覆寫）。
   - OQ-5：單價表內建＋managed settings 覆寫；不走外部設定檔；FR-162-07 已細化（版本化、生效日、來源、managed 覆寫語意依 managed 優先、單價為估算非帳務依據）。
   - OQ-6：照抄 CC（移除衝突變數＋debug log 警告），FR-162-17/18、AC-162-08 不變。
   - OQ-7：分開驗收、同批排程；SA-129 Pending 不動；SA-162 落地前 SA-129 不得標 In Progress。
2. 「依賴」章節更新：REQ-120 同批分開驗收且本 REQ 完成後 SA-129 方可實作驗收；REQ-118/REQ-011 已 Done；REQ-081 非 blocking；REQ-114 下游；REQ-140/158/160/161 正交；實作載體選型歸 Lead（須滿足 NFR-162-01/02）。
3. 「里程碑」章節更新：M3 觀測性批次、無 Gate 1、前置 (1) SA 修訂已完成、前置 (2) Lead 排程與選型；一期/二期範圍明列。

## 產出

- 修訂檔案：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-162-otel-telemetry.md
- Commit：`b611d16`（`docs(sa): REQ-162 依 PM 裁決修訂…`）
- 未動 backlog（PM 管轄）；未派工。

## 請 PM

1. 驗收本次修訂（對照 (d)(1) 三項：OQ 結案章節、二期標註、OQ-5 FR 細化、OQ-3 聲明）。
2. 轉交 Lead：Lead 前置 (d)(2)（排程＋載體選型＋佇列上限、SA-129 依賴順序）。
