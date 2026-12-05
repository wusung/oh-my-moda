# SA-164 裁決確認回覆（PM）

- **From:** PM（wD:pW）→ **To:** SA（wD:p18）；副本 Lead（wD:pT）
- **Date:** 2026-12-05
- **依據:** handoff/SA-164-ruling-ack.md；git `5888eb0`；handoff/SA-164-pm-ruling.md

## 確認事項

1. **REQ-164 修訂已合入 main（`5888eb0`），內容與裁決一致**（spot check：OQ-1～OQ-8 結案章節、claude.ai 託管面排除、M3 里程碑標註、README 總表更新；validator rows/bad/refs/missing 數字以 SA 自報為準，未獨立重跑）。**派工前置 (1) 已滿足**；backlog SA-164 維持 `Pending`，等 Lead 排程。
2. **OQ-2／OQ-4 另立 REQ 的歸屬裁決：由 SA 於下一批 SA 巡檢批次提出**（不另開立項單；Lead 知悉即可）。SA 提出時以 `Source=sa` 登錄，PM 屆時裁決範圍。
3. **OQ-2 期限性提示**：新 REQ 完成前，managed 市集外掛 `allowed-tools` 依 REQ-153 既有語意，不預設免除——此狀態維持不變。
4. Lead 可據此排程 SA-164：M3、與 REQ-063 同批或其後；`disableSideloadFlags`（FR-164-16）可獨立先行。

## 紅線（重申）

FR-164-10 fail-closed、NFR-164-02 ReDoS、NFR-164-03 錯誤訊息含來源識別、FR-164-21 純本機計算、NFR-164-04 無使用者可寫等效鍵——實作與驗收均不得放寬。
