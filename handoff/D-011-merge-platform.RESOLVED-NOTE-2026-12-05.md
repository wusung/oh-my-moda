**Task ID:** D-011
**類型:** merge-platform 合併單歸檔說明（2026-12-05）
**原檔:** `handoff/D-011-merge-platform.md` → 已更名 `D-011-merge-platform.RESOLVED-2026-12-05.md`

## 背景

BATCH-20261205-1959（platform，2026-12-05）開批時收集到本合併單，但其工作已於批次開出前全部完成；批次為零新增合併的重驗（build＋447/447 tests 全綠）。platform 於批次報告「給推進器／lead 的附註」建議評估歸檔，避免推進器重複開批次。

## 事實核對（Lead 實測）

- `git merge-base --is-ancestor 32741f8 develop` → 成立（D-011 程式碼 commit 已入 develop）
- `git merge-base --is-ancestor cec40ed develop` → 成立（platform 測試／QA 報告 commit 已入 develop；develop tip = `cec40ed`）
- `git worktree list`：僅 main 與 develop；`D-011-auto-warning` 分支不存在（已合併並刪除）
- D-011 原始合入與驗證：platform 於 2026-12-05 約 19:57 完成合併驗證（4/4 驗收 PASS），報告見 `oh-my-moda/docs/test-reports/D-011.md`、`oh-my-moda/docs/qa/D-011.md`（隨 cec40ed 入庫）
- 批次重驗：`docs/batches/20261205-1959.md`（build exit 0；447 passed / 0 failed；`--permission-prompts auto` stderr 警語 1 條、`--help` 含 NO sandbox 文字）

## 處置

- 原合併單更名保存（不刪除），作為「已消化」憑證；推進器不應再以此合併單開批次。
- 同類預防：今後 swe 合併單在 platform 驗證完畢且分支／worktree 清理後，由 lead 於收到批次報告時比照歸檔。
