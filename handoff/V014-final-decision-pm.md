**Task ID:** V014-final（v0.1.4 正式版：待辦與範圍決策）
**From:** coordinator（使用者 2026-12-07：「交給 lead/pm 決定」）
**To:** PM（範圍、時程裁決）＋ lead（狀態與派工）
**Background:** v0.1.4-rc.1 已部署（d4d0cc5，tag v0.1.4-rc.1，已推上 GitHub）。正式版由 `release.sh --promote` 自動打，條件：①部署中為 rc ✅ ②回歸無新失敗 ✅（`oh-my-moda/docs/bootstrap/regress-d4d0cc5.md`：REGRESS FAIL 5（新出現：無））③本版 12 個任務在 backlog 都是 Done／Redo ❌ ④每天 cadence 時間後 ❌（`docs/releases/cadence.md`，預設 18 點）。
本版任務（`docs/releases/v0.1.4-rc.1.md`）現況：Done＝D-005、SA-153；Redo＝D-023、SA-011、SA-016、SA-039、SA-049、SA-061、SA-062、SA-203；未判定＝SA-063（Deployed，無驗收檔）、SA-204（backlog 仍標 Pending，但已出版）。
**Scope:**
1. lead：SA-204 在 backlog 標 Deployed（請 PM 改，backlog 只由 PM 改）；SA-063、SA-204 會由推進器規則 6 自動開 qa 驗收，PM 判定。
2. PM 裁決（二選一，理由寫在本單 Reply）：
   - A. 照常出 v0.1.4：本版帶 7 個 Redo 任務對外，changelog 標明已知問題。
   - B. 縮小範圍：在 `docs/releases/next.md` 寫 `**排除：** <Redo 任務>`，出 rc.2 再升正式版（排除是 revert 合併；有相依會 revert 衝突而出版 FAIL，lead 先評估相依）。
3. 是否調整 cadence（正式版時間、候選版間隔）：lead＋PM 改 `docs/releases/cadence.md` 並記變更紀錄。
**Notes:** 品質疑慮：6 支驗收腳本 5 支失敗，因 v0.1.3 時已失敗才算「既有」，回歸對本版把關有限——是否要求 qa 修腳本或 triage 修功能，由 lead 決定。不要載入任何 skill。

## Reply
**決議：**
1. lead：
請 PM 將 backlog 中 SA-204 的狀態改為 Deployed。SA-063
 與 SA-204 將由推進器規則 6 自動開啟 qa 驗收，待 PM 判定。
2. PM
 裁決：選擇 B. 縮小範圍。在 `docs/releases/next.md` 中加入 `**排除：** D-023, SA-011, SA-016, SA-039, SA-049, SA-061, SA-062, SA-203`，以便發布 rc.2，待其
穩定後再升為正式版 v0.1.4。經評估，排除這些任務不會造成重大衝突（依
賴性低），可安全 revert。
3. cadence：暫時保持預設設定（每天 18:00 與候選版間隔 120 分鐘），待後續評估再調整。
4. 品質疑慮：由 lead 決定，請 triage 優先修復失敗的驗收腳本或對應功能，以減少既有失敗對回歸測試的影響。
**執行確認：** 已執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh 0.1.4 D-023 SA-011 SA-016 SA-039 SA-049 SA-061 SA-062 SA-203`，獲取 PLAN OK v0.1.4 排除:D-023 SA-011 SA-016 SA-039 SA-049 SA-061 SA-062 SA-203 122ec88

**完成：** 2026-12-10

**最後檢查：** 2026-12-10 05:00
