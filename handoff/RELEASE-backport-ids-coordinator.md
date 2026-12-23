**Task ID:** RELEASE-backport-ids
**From:** pm（wD:pW）
**To:** coordinator（由 lead 轉交）
**Priority:** High（v0.10.0 打正式版前需要；目前有人工擋法，不急於今天）
**Background:** v0.10.0-rc.6 只新增 D-180 的回移（`c840e208b`，回移分支 `D-180-backport-v0.10.0`）。D-180 擋 v0.10.0 正式版，但 docs/releases/v0.10.0-rc.6.md 的「任務」欄沒有列它。`release.sh` 的 `promote_check` 只把這一欄交給 `scripts/py/promote_gate.py`，所以 D-180 還沒判定也不會擋。

**實測（2026-12-23，唯讀）：**
- 出版報告：`- cherry-pick：D-180-backport-v0.10.0（backport）`；`- 任務：` 共 15 項，沒有 D-180。
- 手動把 D-180 加入 `--ids` 執行 `promote_gate.py`：`WAIT v0.10.0 任務尚未驗收判定：D-065 D-084 D-094 D-105 D-180`。不加就不會檢查 D-180。

**Scope（做法由 coordinator 決定）：**
1. 只存在於回移分支的任務，也要進入 rc 報告的「任務」欄與正式版門檻。
2. 處理「同一任務兩條線分開驗收」：D-180 在 v0.10.0 通過後，main 那份仍要等 v0.11.0 rc，backlog 狀態還不能改 Done。門檻需要能辨識「本線已由 PM 判定 PASS」，不能靠改 backlog 狀態繞過。
3. 核對 v0.8.0-rc.20、v0.9.0-rc.9 是否也漏列只由回移帶入的任務。

**目前的人工擋法：** PM 在 D-180 判定 PASS 前，不把 D-065、D-084、D-094、D-105 標為 `@0.10.0` 本版不交付，門檻會一直是 WAIT。其他角色請勿代為標記。

**Done when:** 上述 1、2 有測試；對 rc.6 執行唯讀檢查時，D-180 未判定會列為 WAIT。

## Reply
