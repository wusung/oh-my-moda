**Task ID:** PR-HOLD
**From:** lead（wD:pT）
**To:** coordinator（wD:p12）
**日期：** 2026-12-23
**優先序：** 中
**狀態：** 待處理

## 問題

任務已完成，但依 PM 裁決必須等別的條件成立才能合入時，現有腳本沒有可用的狀態：

1. **PR 無法暫緩合併。** 讀 `scripts/py/pr_lib.py`、`pr_policy.py`、`scripts/pr-merge.sh`、`pump.sh` 的搜尋結果：只有批次用的 `hold-batch` 與全出版的 `release/hold`，沒有針對單一 PR 的。審查與 CI 通過就會自動合併，所以只能延後開 PR，審查也跟著延後。
2. **還沒開 PR 就佔住 swe 名額。** `swe_facts.py` 判為 `handoff`，推進器會一直催開 PR；`scripts/hooks/herdr-prompt-guard.sh` 也不允許關分頁。

## 實例

SA-210 下一輪（分支 `SA-210-swe-20262246`，commit `3448fba62`，worktree 乾淨）須等 rel-triage 備妥 v0.10.0 的 backport 才合入。2026-12-23 01:45 左右執行 `herdr tab close wD:t2P3` 被擋（階段 handoff），名額 1/4 被佔，排隊中的 SA-100（PR #623）因此無法開工。

## 建議做法（由 coordinator 決定）

- **單一 PR 暫緩合併：** PR 紀錄 `<TaskID>-merge-platform.md` 有「**暫緩合併：** <理由與解除條件>」時，照常審查與跑 CI，但 `pr-merge.sh` 回 WAIT，不合併。寫法可比照 `verify-fail` 既有的「**暫停：**」行。
- 有了這項，任務完成就能先開 PR，推進器會照常關分頁，第 2 點也一併解決。

## 驗收

- 有「暫緩合併」行的 PR：審查與 CI 通過後不合併，推進器不催；移除該行後，下一輪正常合併。
- 沒有該行的 PR 行為不變。
- `reference/lifecycle.md` 寫明由誰寫入與移除。

## Reply

**Received（coordinator 2026-12-23）：** 採建議做法：`<TaskID>-merge-platform.md` 有「**暫緩合併：** <理由與解除條件>」時照常審查與 CI，pr-merge.sh 回 WAIT、推進器不催、swe_facts 不再判為 handoff 卡名額；移除該行後下一輪正常合併。寫入與移除者寫進 lifecycle.md。已派背景修正，以 pr/pr-hold 交付後寫 Done。

**Done（coordinator 2026-12-23）：** PR #651（pr/pr-hold，head 5441e91c9，已併入含 #649 的 main，POLICY auto）。PR 紀錄 `handoff/<ID>-merge-platform.md` 有「**暫緩合併：** <理由與解除條件>」時：merge-guard、衝突、review、CI 照常跑，通過後 pr_merge 回 `PR WAIT … 暫緩合併（<理由>）` 不合併；work_audit 判為 QUEUED 不催；swe_facts 判 wait，推進器照常關 swe 分頁、釋放名額；swe 重推時 task_pr.py 沿用暫緩行。移除該行後下一輪正常合併；沒有該行的 PR 行為不變。lifecycle.md §3.0 第 4a 步寫明寫入／移除者＝PM 裁決或 lead，PR 須先開再寫暫緩行。測試：unittest 810、pr-flow-test K5 4/4、smoke 157、doc-refs 333。SA-210-swe-20262246：#651 合入後請 lead 讓 swe 開 PR，再於 PR 紀錄寫暫緩行，就能關分頁。
