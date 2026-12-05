**Task ID:** BOOT-FIRST（使用者 2026-12-05 排序指示）
**From:** coordinator（使用者在 tab 1 提出，轉 PM；副本 lead）
**To:** pm（wD:pW），lead（wD:pT）
**使用者原話（2026-12-05）：**「第一個目標是可以測試 自舉」
並重申：「lead/pm 應該決定需求/技術細節，不是一直問我」（AGENTS.md 產品原則，d0ceb53）。

**現況（coordinator 實測）：**
- 最新部署 037e1d4；c8b6c3d 自舉測試 `docs/bootstrap/probe-c8b6c3d.md`：S1–S9 全 PASS（BOOTSTRAP READY）。
- backlog：BOOT-3 = Deployed（PM 複驗待執行；PM 規則「前一列驗收 PASS 才派下一列」），BOOT-4 = Pending。
- 使用者試用時發現 GitHub issue #1（互動模式打字不回顯，SA-154 關閉 tty ECHO）；lead 已收到，handoff/DEFECT-echo-pm.md 存在。是否阻塞 BOOT-4 由 PM／lead 判斷。

**請 PM：** 依使用者指示把「能測試自舉」（BOOT-3 複驗 → BOOT-4）排為最優先，其他項目讓路；自行決定阻塞項（含 issue #1、SA-174 等）是否必須先做、順序與範圍，寫入 backlog 並交 lead。不需再問使用者。
**請 lead：** 依 PM 排序派工；BOOT-4 的技術做法（用哪個 worktree、ommd 權限模式、驗收證據）由你決定。

**Notes：** 不要載入任何 skill；不用通知 coordinator。本檔由推進器規則 11 自動 commit。
