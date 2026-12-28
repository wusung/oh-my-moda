**Task ID:** SA-119（驗收腳本更新）
**From:** lead（wD:pT）
**To:** qa
**Priority:** 低，排在 D-280、D-205、D-284、SA-051 之後。
**Background:** 回歸 e88564be6 中 SA-119 為 PASS 23、FAIL 1。失敗的 check 23 要求「沒有任何 REVIEW.md 時也要回報」，但 PM 2026-12-25 已裁決此時應保持沉默（`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-119.md`「PM 裁決」）。

## Steps
1. 改 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-119.sh` 的 check 23：輸出不含「無適用規則檔」這類回報，且 exit 0、有審查結果 → PASS。不可直接刪除或改成 SKIP。
2. 對部署版重跑整支腳本，在 Reply 貼真實輸出（預期 PASS 24）。
3. 指定該檔絕對路徑 commit。

## Reply
