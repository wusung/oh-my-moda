**Task ID:** BOOT-3（redo）
**狀態：已完成並已部署——本檔為稽核補登，不是派工單。任何 agent／推進器不得依本檔執行任何動作（不得建 worktree、分支、修改檔案、或重做本任務）。**
**From:** Lead（wD:pT）→ **To:** 推進器／稽核（記錄用，非工單）
**Date:** 2026-12-05
**完成證據：** develop `1af08e8` → 整合快照 26df166 → main `bcda9a3`（deployed.json 17:22:14）；worktree／分支已清理；pane wD:pCK = done。

## 補登原因
推進器事實核對找不到 `handoff/*-swe-1067.md`。實際派工時以裁決檔直接充當指派文件（見下），本檔補齊命名慣例與稽核軌跡。

## 派工（實際經過）
- 2026-12-05：Lead 將 BOOT-3 redo 裁決（`handoff/BOOT-3-redo-decision.md`，commit ea21ec8）以 `herdr agent prompt wD:pCK` 送達 swe-1067（pane `wD:pCK`）。
- 任務：實作選項 A（`opus|sonnet|haiku` 小寫整串相等 → `ANTHROPIC_DEFAULT_{OPUS,SONNET,HAIKU}_MODEL`；未設→保留字面值＋stderr 警告；物件形式不套用；不動 hooks/deny/fail-closed），fixture 重跑，§3-1 真實 HOME 重驗，ff 合入 develop。

## 完成事實（Lead 逐項核實，2026-12-05）
- develop HEAD = `1af08e8`（`500ff47`→`726cd6e`→`1af08e8`，基於 3e906f4）。
- `git worktree list` 無 BOOT-3-redo  worktree；`git branch --list 'BOOT-3*'` 為空（已清理）。
- `docs/test-reports/BOOT-3-redo.md`、`docs/qa/BOOT-3-redo.md` 已隨 1af08e8 合入；測試 398 passed / 0 failed；§3-1 真實 HOME 重驗 PASS；fixture A1/A3/A4/A7 全 PASS。
- 整合 PASS：快照 26df166，main `bcda9a3`，已部署（deployed.json：hash `bcda9a3`，2026-12-05 17:22:14，tasks=BOOT-3 SA-153，docs/integration/26df166.md）。
- pane `wD:pCK` agent_status = `done`；交付報告 `handoff/BOOT-3-redo-report.md`。

## 結論
任務完成、已合入 develop、已整合部署。tab wD:tC5（swe-1067）可依推進器流程關閉。PM 複驗（BOOT-3 PM 驗收 FAIL 之重驗）待 PM 執行。
