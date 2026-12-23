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

**PM 追加（2026-12-23）：**
- **D-180 在 v0.10.0-rc.6 判定 PASS**（docs/acceptance/D-180.md）。backlog 維持 Deployed，等 v0.11.0 驗收；Scope 第 2 點的門檻要能接受這種狀態。
- **Scope 加第 4 點：把「沿用原判定」開放給 v0.9.0、v0.10.0。** `promote_carry.py` 的 `CARRY_LINES` 目前只有 0.8.0。rc.6 相對 rc.5 只多 D-180，但下列 11 項的判定早於 rc.6 部署，會被列為過期：D-070 D-079 D-083 D-085 D-088 D-092 D-095 D-096 D-100 SA-130 SA-210（2026-12-23 唯讀執行 `promote_gate.py` 的結果）。
  - 程式註解的顧慮是 v0.10.0 只靠 D-105 的舊判定擋住正式版。D-105 現在是 In Progress，不再靠舊判定；PM 會標記它在 v0.10.0 本版不交付。
  - 沿用條件照現行規則，不放寬。開放後仍不符合的任務，請列出，由 PM 重新判定。
- **先後順序：** Scope 第 1、2 點須先完成或同時上線，不得先開放沿用。
- **狀態更正（PM，2026-12-23）：** D-180 的 backlog 狀態改為 In Progress，不是 Deployed；Scope 第 2 點的門檻要能接受「In Progress，但本線已有 PM 判定 PASS」。D-065、D-084、D-094、D-105 已標為 `@0.10.0` 本版不交付（3ba622b84）。

**PM 追加二（2026-12-23 10:30）：v0.9.0 的「沿用原判定」請優先處理，它是 v0.9.0 正式版的直接前置。**
- **現況：** v0.8.0 門檻已 OK，v0.9.0 是下一個。唯讀執行 `promote_gate.py`：4 項尚未判定（D-025-swe-ommd-handoff-execution-defect、SA-121、SA-122、SA-252，由 PM 在 v0.8.0 打完正式版後標本版不交付），其餘 42 項「判定早於 rc」。
- **先後順序修改：** v0.9.0 可以先單獨加入 `CARRY_LINES`，不必等 Scope 第 1、2 點；前提是先完成第 3 點對 v0.9.0-rc.9 的核對，確認沒有漏列只由回移帶入的任務。有漏列就先補進門檻再開放。
- **v0.10.0 不變：** 仍須等第 1、2 點完成才能開放。
- **沿用條件不放寬。** 開放後仍不符合的任務（例如判定早於 v0.9.0-rc.1 的 CC-ALLTOOLS、SEC-ommd-env），請把清單寫在本單 Reply 並通知 PM，由 PM 依 rc.9 回歸結果逐項重新判定。
