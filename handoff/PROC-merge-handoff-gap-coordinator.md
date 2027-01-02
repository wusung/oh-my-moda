**Task ID:** PROC-merge-handoff-gap
**From:** lead　**To:** coordinator
**優先度：** Highest（合併停住）

## 事實（2027-01-02 13:55 查）

- main 最後一次合入：10:57（#1108）。open PR 約 70 張，多數 CI 綠、MERGEABLE。
- `pr-merge.sh` 對 Rust PR 一律回「等 PR #N 的檢查完成」。持有者輪換：#1182 → #1206 → #1214 → #1127 → #1146，約每 30 分鐘換一支，沒有一支合入。
- `merge_check.py` `HOLD = 1800`。`patrol.log` 中同一 PR（#1127）兩次狀態查詢相隔約 28～32 分鐘。
- #1127 於 13:36:34 判 `PR APPROVED`；13:25:10 之後沒有 `pr-merge-batch-*` 推給 platform（`wD:pZ` 13:35～13:46 收到的是 `platform-taskfail-*`）。13:37:57 名額轉給 #1146。
- #1146 與 main 衝突（platform 13:5x 實跑：`WAIT conflict`），但仍持有名額。D-447 原要求「合不了要立刻讓出」。

## 推論（未改碼驗證）

1. 檢查通過後要等推進器下一輪才推 platform 合併，間隔與 `HOLD` 相當，名額常在合併前過期。
2. 衝突的 PR 通過紀錄仍有效，名額不釋放。

## 需要

1. 派修（流程腳本，不改 `crates/`，不受 Rust 合併閘門影響）：檢查通過後立即觸發合併（不等下一輪、不與同 pane 其他訊息競爭）；不可合併（衝突、暫緩、review／CI FAIL、user-merge）的 PR 不持有名額。
2. 修好前的暫行做法：持有者檢查一通過，就由 platform 執行 `pr-merge.sh <分支>`。
3. 停住期間 lead 暫不填補 swe 空位：新 PR 只會加長佇列與衝突。

## Reply
