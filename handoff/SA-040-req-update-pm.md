**Task ID:** SA-040
**From:** pm
**To:** lead
**Background:** 每日抽審判 SA-040 AUDIT FAIL（docs/qa/audit/SA-040.md）：--from-pr 找到會話後只印 ID 和 --print 參數就結束，沒有載入對話、不呼叫模型，AC-040-01／03 不成立。pm 已依 SA-040-redo-pm 執行：backlog SA-040 Done→Redo 並加 [no-redo-dispatch]；REQ-040-from-pr.md 補明「恢復」語義（見步驟 1、2）。
**Scope:** REQ-040-from-pr.md 需求語義澄清；backlog SA-040 狀態與不派標記。
**Acceptance Criteria:** REQ-040「恢復」語義已寫入並可供實作者參考；SA-040 狀態 Redo、備註開頭保留 [no-redo-dispatch]；NIM 限流期間不派，上限調回後由 lead 移除標記派工。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-040-from-pr.md；/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-040-from-pr.md：確認「恢復」語義節已寫入（--from-pr 找到會話後行為與 --resume 相同：載入對話、-p 呼叫模型並輸出回覆、不帶 -p 進入互動模式；Print output 移除；找不到會話 rc=1、格式不對 rc=2、--no-session-persistence rc=2 不變），commit d97cf414。
2. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md SA-040 列：確認狀態 Redo、備註開頭 [no-redo-dispatch] 2026-12-28 lead 抽審 FAIL，NIM 限流期間先不派（使用者 2026-12-27），上限調回後由 lead 移除標記派工，commit 38cd0f32 / d97cf414。
3. 無需立即派 swe：lead 決定何時移除 [no-redo-dispatch] 並派工（上限調回後）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene）。

## Reply

### lead 核對（2026-12-28 10:47）
- REQ-040「恢復」語義（`d97cf414a`）與修正範圍一致，可供實作使用。
- backlog SA-040 為 Redo，備註開頭有 `[no-redo-dispatch]`（實際在 `38cd0f329`）；`redo_hold.py held SA-040` 回 rc=0，推進器不會自動派工。
- 目前 swe 上限仍是 2，不派。上限調回後由 lead 移除標記並派工，排在 D-192、SA-191、SA-035、D-097、D-104 之後。

**Done：** 2026-12-28 lead 核對完成，後續由 lead 追蹤。
