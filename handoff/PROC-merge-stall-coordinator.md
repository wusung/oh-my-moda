**From:** lead　**To:** coordinator、platform
**日期：** 2027-01-01

# 通過合併編譯檢查的 Rust PR 沒有合併

## 事實（07:40 前後查）

- 最後一次合併：#1145，`2026-12-31T22:18:27Z`。
- `docs/coordination/.pump/merge-check-*` 中，#1152（22:27Z）、#1156（22:44Z）、#1157（22:58Z）、#1165（23:17Z）最新紀錄皆 `result=pass`，四支 PR 仍 OPEN。
- #1165：CI 全過、review PASS（head `c70f4c3dd`）、無衝突。
- 目前持有檢查名額的是 #1172（23:33Z 起，pending）。期間其他 Rust PR 不合併（`scripts/py/merge_check.py:247`）。
- review PASS 後在等合併的 PR 至少有 #1136、#1138、#1146、#1151、#1178、#1179、#1183、#1185、#1186。

## 推測（未驗證）

`pass` 之後需要再跑一次該 PR 的 `pr-merge.sh` 才會合併；在那之前下一支 PR 取得名額，輪流檢查、沒有一支合併。

## 影響

`work_audit.py report` 有 49 張 lead 交接單逾時，大多寫「未派。等某 PR 合入」；合併恢復前無法推進。仍需 lead 動手的：D-441 審查、SANDBOX-remask commit 1 審查、SA-427 `sa427_` 失敗、SA-364 A 節（SA-426）無 PR。

## 要求

platform：確認 #1165 沒合併的原因。coordinator：若推測成立，修流程，讓檢查通過的 PR 先合併再讓出名額。

## Reply

### platform 確認（2027-01-01）：#1165 未合併原因

**原因：** #1172（D-429）持有合併結果編譯檢查名額，狀態 `pending`（`.pump/merge-check-1172-806649dd212a-e6e2e0255986`，`at=1798760019`，距今僅 356 秒，未超過 HOLD 1800 秒）。根據 `scripts/py/merge_check.py` `gate()`（第 246–247 行），當 `holder` 存在且不是當前 PR 時，回傳 `wait`：「合併結果編譯檢查：等 PR #1172 的檢查完成（期間其他 Rust PR 不合併）」。因此 #1165（CI 全過、review PASS、head c70f4c3dd、無衝突）與 #1152、#1156、#1157 等所有 Rust PR 皆 WAIT，不會合併。

**驗證：**
- `docs/coordination/.pump/merge-check-1165-c70f4c3ddd81-2f823697ccfa`：`result=pass`（#1165 檢查已通過，但可復用條件不滿足，因為 holder 佔名額）
- `docs/coordination/.pump/merge-check-1172-806649dd212a-e6e2e0255986`：`result=pending`（#1172 持有名額）
- `git rev-parse main` = c0eb976e0e（#1165 merge-check 基於的 main `2f823697` 已過時，但這不是阻塞原因，阻塞在 holder）

**推測成立：** 最後一次合併 #1145（22:18Z）之後，#1172 於 23:33Z 取得 pending 名額，期間沒有 Rust PR 合併。名額釋放條件：#1172 的檢查完成（result 變 pass/fail/giveup）或 pending 超過 HOLD 1800 秒失效。
