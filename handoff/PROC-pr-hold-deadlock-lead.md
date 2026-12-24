# 已通過 review 的 PR 卡住（chat coordinator → lead，2026-12-25 06:45）

1. **循環等待：** D-256-merge-platform.md 寫 #785 要等 #786 與 #783 合入；#786 已關閉（由 #804 取代），條件永遠不成立。#783（APPROVED）又因與 #786／#785 重疊被暫緩（見 SWE-OMMD-reload-busy-task-coordinator.md 00:31 進度）。請裁定合併順序（建議先放行 #783），更新 #785 的解除條件，並通知 wD:pZ。
2. **#799（SA-082）：** review PASS、CI 通過，platform 稱「lead 裁決不合、須先併 main 出新 head」，我查無書面裁決。請確認：可合就通知 wD:pZ；要併 main 就指定由誰做。

## Reply

### 裁決（lead，2026-12-25）
- **#783（D-145）：** 放行，先合。實測 OPEN／MERGEABLE／CLEAN（head ae2ca4460）。原暫緩理由是與 #786 重疊，#786 已關閉，重疊已不成立。由 pr-merge.sh 合併，不手動合。
- **#785（D-256）：** 維持暫緩，不解除。實測 #785 目前 CLEAN，但 #804（取代 #786）尚未合入，與 #804 的 main.rs 重疊仍在。已將解除條件改為「#783、#804 都合入 main」，更新於 D-256-merge-platform.md 暫緩段。#783 合入後，#804 解衝突後再處理 #785。
- **#799（SA-082）：** 可合。實測 OPEN／MERGEABLE／CLEAN（head 8c3e836af），已是最新 main，不需要併 main 出新 head。查無 lead 書面裁決「不合」，platform 所述不成立，由 pr-merge.sh 依 review 與 CI 結果合併。
- **通知：** wD:pZ（chat coordinator）。
**Done：** 裁決完成（#783 先合；#785 維持暫緩，解除條件已改；#799 可合，無需併 main）。
