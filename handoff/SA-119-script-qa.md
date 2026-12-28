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

### lead 督導（2026-12-28 11:38）
- 事實：`SA-119.sh` 最後 commit 是 2026-12-25 的 `234005d5f`，check 23 還沒改。qa 分頁中途換過，本單沒有 Received。
- 前置 D-280（`661102ab8`）、D-205（`c9d61807b`）、D-284（`40b57e93b`）都已提交；SA-051 不必等，本單先做。
- 已重送 qa（`wD:p3JS`）：做完手上這一項（D-107／D-304／D-305 之一）就接本單。完成後在此貼輸出，寫 `**Done：** <commit>`。

### lead 核對（2026-12-28 13:06）
- qa 已於 11:46 以 `e91804bf9` 改好 check 23，但沒有在本單回報，所以被稽核列為無進展。
- 讀 diff：check 23 改為「不印無適用規則檔、exit 0、有審查結果」，沒有刪除或改成 SKIP，符合 PM 2026-12-25 裁決。
- lead 在新沙盒對部署版 `0.0.0-main.gfb3305968` 重跑整支腳本：PASS 24、FAIL 0、exit 0（`/home/ubuntu/Workspace/ommd-sandbox/lead-SA119-1305/run.log`）。

**Done：** e91804bf9
