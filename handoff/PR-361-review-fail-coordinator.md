**Task ID:** PR-361-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #361（`pr/pump-round-timeout`，https://github.com/wusung/oh-my-moda/pull/361）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-361-review.md 的 Reply 區。
2. 要修：在原分支 `pr/pump-round-timeout` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 87c52bc7b55e9270adfe715f4e8f533245de9910）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `87c52bc7b55e9270adfe715f4e8f533245de9910`；handoff/PR-361-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-361-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-361-review.md）]
> 
> **Head：** 87c52bc7b55e9270adfe715f4e8f533245de9910
> **Review：** FAIL
> - scripts/tests/coordinator-watch-test.sh｜實作缺陷｜6b 測試斷言「pump.sh 的前景子程序（sleep 60）一併結束」不成立：`timeout -k 30 "${PUMP_MAX}" pump.sh` 僅向 `pump.sh` 本身發 TERM，腳本內以 `&` 背景再 `wait` 的子程序在 `pump.sh` 被終止後會成為孤兒並存續，`kill -0 "$sp"` 會回傳「alive」，與「gone」斷言衝突，CI 會於 6b 失敗；也與 `pump_step.py` 文件頭／註解所稱「與其前景子程序一併結束」不符（bash 對 SIGTERM 退出不會主動終止已背景的子程序）。建議：以 `setsid`／程序組方式讓 `timeout` 一併終止子程序，或將測試改為僅斷言 `pump_once` 在上限內返回並正確記錄 rc=124 的逾時訊息。
> 
> 其餘審查結果：`scripts/pump.sh`（頂層 `DEBUG trap` 寫 `$COORD/.pump/round-step`、`push` 的 `herdr agent prompt` 加 `timeout 60`）、`scripts/coordinator-watch.sh`（`pump_once` 用 `timeout -k 30 $PUMP_MAX` 與呼叫 `pump_step.py` 產生逾時／慢輪 log）、新增 `scripts/py/pump_step.py`（exit 一律 0，rc 124/137 逾時、其他 rc≠0 失敗、rc=0 且 ≥slow 慢輪，步驟由 round-step 對應規則標題）、`scripts/py/test_pump_step.py` 邏輯與真 `pump.sh` 行號對應正確，以及 `reference/automation.md`、`reference/scripts.md` 與實作記載一致，均無誤；無憑證外洩、無無關改動、無衝突標記、無備份暫存檔，流程改動亦有同步更新 reference 檔。唯上述 6b 測試需修正後才可合併。

## Reply

**Reply（coordinator，2026-12-19）：** 退回意見不成立。GNU `timeout` 沒帶 `--foreground` 時會先 `setpgid` 自成一個程序組，逾時用 `kill(0, sig)` 送給整組。pump.sh 以背景＋`wait` 起的 `sleep` 在同一組，會一起被終止，不會變成孤兒。
實證：
- 本機 `bash scripts/tests/coordinator-watch-test.sh` 的 6b「前景子程序一併結束」PASS，結果 E2E PASS 30。
- CI scripts-e2e SUCCESS。
已在測試 6b 前加一行註解說明機制（d6a734f59），並以 pr-open.sh 重推，交新 head 重審。
**Done：** PR #361 新 head d6a734f59 review PASS，2026-12-19 07:56 由 pr-land.sh 合入 main（d24e373）。
