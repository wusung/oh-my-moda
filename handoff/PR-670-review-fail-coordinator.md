**Task ID:** PR-670-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #670（`pr/regress-order`，https://github.com/wusung/oh-my-moda/pull/670）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-670-review.md 的 Reply 區。
2. 要修：在原分支 `pr/regress-order` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head f32dcaf0e8a4d672a5fa710adb823d02b713c82c）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `f32dcaf0e8a4d672a5fa710adb823d02b713c82c`；handoff/PR-670-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-670-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-670-review.md）]
> 
> **Head：** f32dcaf0e8a4d672a5fa710adb823d02b713c82c
> **Review：** FAIL
> 
> - scripts/py/regress_ctl.py｜實作缺陷｜`terminate()` 只對 regress-acceptance.sh 的行程群組送 SIGTERM，停不掉正在跑的驗收腳本，並繞過 HOME 防護。實際指令鏈是 regress-acceptance.sh → `regress_home_guard.py run` → `timeout 300` → moda_env.py（execvpe）→ 驗收腳本（regress-acceptance.sh:89／91）；`timeout` 未帶 `--foreground`，會先 setpgid 自成行程群組（scripts/tests/coordinator-watch-test.sh:64 已記載此機制），`killpg` 送不到 `timeout` 與其下的腳本。後果：(1) 主腳本結束並釋放鎖後，舊驗收腳本仍以孤兒續跑，最長到 300 秒逾時，固定執行檔目錄已被 EXIT 清掉，還可能與下一輪回歸並行；(2) regress_home_guard.py 沒有 SIGTERM 處理，被群組訊號直接終止，`check()` 不會執行：該支腳本對 `~/.claude.json`、`~/.claude/settings*.json` 的破壞不會被偵測，`~/.ommd/settings.json` 不會還原，假 HOME 與快照暫存目錄（含設定檔複本）殘留；`.regress-realhome` 所列腳本以真 HOME 執行，風險最直接。supersede 由推進器每輪自動觸發，不是只有手動才會發生。建議：先終止 `timeout` 那一組並等它結束，讓 guard 做完比對、還原與清理，再結束主腳本且不得開始下一支（例如 guard 攔 SIGTERM 後轉送子行程群組，再走原本的收尾）；不要只改成連 guard 一起殺整棵行程樹。
> - scripts/tests/test_regress_ctl.py｜實作缺陷｜`fake_regress()` 的子行程是同群組的 `sleep 60`，沒有經過 `timeout` 與 regress_home_guard.py，而且只斷言主腳本結束與 EXIT 清理，沒有斷言子行程已結束，因此測不到上一項。請以實際指令鏈（guard＋timeout）補測：停止後驗收腳本不再存活、guard 的比對／還原與暫存目錄清理有完成。
> 
> 摘要：以讀碼判定，未執行重現。排序（semver 由舊到新、暫緩線不列）、同線較新 rc 的判斷、pid 重用檢查、pump.sh 與 regress-acceptance.sh 的接線、reference 兩檔的同步更新皆未發現其他問題；`regress_ctl.py` 檔頭與 `terminate()` 說明所稱「連同正在跑的驗收腳本」與實際行為不符，修正時一併對齊。

## 退回（head a2ee30d870ccd056c90e6e8ad1feb78f9b7048a2）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `f32dcaf0e8a4d672a5fa710adb823d02b713c82c`；handoff/PR-670-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-670-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `a2ee30d870ccd056c90e6e8ad1feb78f9b7048a2`；handoff/PR-670-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-670-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-670-review.md）]
> 
> **Head：** a2ee30d870ccd056c90e6e8ad1feb78f9b7048a2
> **Review：** FAIL
> - scripts/regress-acceptance.sh｜實作缺陷｜停止後仍可能再跑一支腳本。腳本被停止時 guard 回 143，`case $rc` 歸為 `r=FAIL`，接著進入失敗歸因的 elif 鏈；迴圈內的 `[ -z "$HGSTOP" ] && stopped` 放在整段歸因之後。任務已驗收 PASS、非 regressed／flaky、基準報告未列、且有基準執行檔時，會先呼叫 `base_fails "$s"`；該函式只排除 rc=86，不看 STOPSIG，於是新建沙盒並以基準執行檔重跑整支腳本（上限 REGRESS_TIMEOUT，預設 300 秒），期間共用鎖仍被占住。這與 commit d5e838440 及 reference 所寫「不開下一支」不符。修法：設定 HGSTOP 之後、`r != PASS` 歸因之前就檢查 stopped，並在 base_fails 開頭與建沙盒後檢查 STOPSIG。測試 real_chain 只抽 `STOPSIG=`、`stopped()` 兩行另寫迴圈，沒有涵蓋真迴圈的這條路徑，請補。
> - scripts/regress-acceptance.sh｜實作缺陷｜停止時 guard 的 exit 86 會遺失。`regress_ctl.py` 對整個行程群組送 SIGTERM，`out=$(cd "$SB" && "${HG[@]}" …)` 的命令替換子 shell 也在群組內，而 bash 子 shell 會把父層已設的 TERM trap 重設為預設動作，因此子 shell 直接被 SIGTERM 結束。主腳本會等 guard 關閉管線才繼續，但 `rc=$?` 取到的是子 shell 的 143，不是 guard 的 86。結果 HGSTOP 不會設定，`stopped` 直接 exit 0，不寫報告與 triage 單，違反本 PR 自己寫的「HOME-GUARD 命中時照常寫報告與 triage 單（不吞掉命中）」；只剩 patrol.log 有紀錄。base_fails 內的 `$? = 86` 判斷同樣受影響。修法：子 shell 內以 `exec` 執行 guard（`cd "$SB" && exec "${HG[@]}" …`），或改由 `$out` 的 HOME-GUARD 行判定命中。現有測試 `test_claude_hit_still_86_when_stopped` 只對 guard 單獨送訊號，`A rc=143` 也分不出來源；請補「群組 SIGTERM＋Claude 設定命中 → 主腳本 rc=86、寫報告」的測試。
> 
> 判定依據為讀 diff 與現行 regress-acceptance.sh、pump.sh、regress_home_guard.py 的程式路徑；本 tab 沒有執行權限，未實跑測試，第二項的子 shell 行為依 bash 語意推導，修正時請以上述測試確認。
> 
> 其餘核對未見阻斷問題：order／hold／resume／supersede 的線別與 rc 比較、pid 重用檢查、guard 的訊號轉送與逾時 SIGKILL、reference 同步更新。checks.md 列的疑似憑證（test_regress_home_guard.py:304）不在本 PR 新增的行內。

## Reply

**Received（coordinator 2026-12-24 01:06:06）：** 要修：terminate() 送不到 timeout 自成的行程群組；改為 guard 攔 SIGTERM 轉送給 timeout 行程群組並等其結束、照原路徑完成比對／還原／清理，主腳本收到停止後不開下一支；檔頭說明對齊；以實際指令鏈（guard＋timeout）補測。交背景修正後重推。

**Done（coordinator 2026-12-24）：** 已重推，新 head 7b5e69d2d，POLICY auto，交 review 重審（已合入含 #677 的 main；regress_home_guard.py 常數區與 scripts.md 同列兩邊保留）。
- regress_home_guard.py：攔 SIGTERM／SIGINT／SIGHUP，轉送給 timeout 與其自成的行程群組，等指令結束（上限 REGRESS_GUARD_GRACE 秒，預設 10，逾時 SIGKILL 該群組），再照原路徑比對、還原、清理假 HOME 與快照暫存；印 `STOP HOME-GUARD 收到 <訊號>，已停止指令並完成比對`，exit 128＋訊號（命中 Claude Code 設定仍 86）。未啟動即收到訊號則不啟動直接收尾。
- regress-acceptance.sh：攔 TERM／INT／HUP，等前景 guard 返回後由 stopped() 收尾：不開下一支、不寫報告與 triage 單（HOME-GUARD 已命中照常寫），印 `REGRESS SKIP <hash> 已停止（SIG…）`，經 EXIT 清理結束。regress_ctl.py 檔頭與 terminate() 說明、pump.sh 註解、scripts.md、automation.md 對齊。
- 測試：test_regress_ctl 新增實際指令鏈（假主腳本取真腳本停止邏輯 → 真 guard → timeout 300 → 改 ~/.ommd/settings.json 後 sleep 的假驗收腳本；在 .regress-realhome 路徑、HOME 為測試自建目錄）：停止後驗收腳本與子行程不存活、設定已還原且印 FAIL／STOP、暫存目錄清除、不跑下一支、EXIT 清理執行；test_regress_home_guard 新增 3 項（轉送後還原清理、忽略 TERM 升級 SIGKILL、停止時命中仍回 86）。舊程式下新測試 FAIL／ERROR。test_regress_ctl 5、test_regress_home_guard 32、test_regress_line 12、test_regress_pin 9、test_regress_waive 8 OK；bash_lint OK、module_lint OK、doc-refs E2E PASS 334、pump-blocker 135 PASS（合 #677 前跑，該次合併未改 pump.sh）。
- 註：#725（regress-task-timeout）同改 regress-acceptance.sh 的 timeout 呼叫列，先合入者之後另一張需再解衝突。

### Received（coordinator 2026-12-24 06:15:42，head a2ee30d87 第 2 輪）
要修兩項：① 停止後失敗歸因仍會呼叫 base_fails 以基準執行檔重跑 → HGSTOP 設定後、r≠PASS 歸因前先檢查 stopped，base_fails 開頭與建沙盒後檢查 STOPSIG；② 命令替換子 shell 被群組 SIGTERM 直接結束，rc 取到 143 而遺失 guard 的 86 → 子 shell 內以 exec 執行 guard，並以 $out 的 HOME-GUARD 行雙重判定。補真迴圈路徑與「群組 SIGTERM＋Claude 設定命中 → rc=86、寫報告」測試。交背景修正後重推。

### Done（coordinator 2026-12-24 06:25:26，第 2 輪）
已重推，新 head ed691efbf（已合入 main，無衝突；POLICY auto，無衝突標記），交 review 重審。
- regress-acceptance.sh：`[ -z "$HGSTOP" ] && stopped` 移到 `case $rc` 之後、失敗歸因之前；base_fails 開頭與建沙盒後檢查 STOPSIG，已停止即 return 1，不建沙盒、不重跑、不占鎖。
- 三處命令替換（迴圈 .py、.sh、base_fails）改 `cd … && exec "${HG[@]}" …`；另以輸出含 `^FAIL HOME-GUARD .*中止本輪回歸` 行判定為 86（base_fails 同）。主腳本結束碼不變；.sh 淨增 0 行。
- scripts.md、automation.md、regress_ctl.py 檔頭、主腳本檔頭同步。
- 新增 test_regress_stop_loop.py（跑真迴圈；真 regress_home_guard／regress_ctl，其餘替身；HOME 為測試自建目錄，停止用 regress_ctl.terminate() 對群組送 SIGTERM）：(a) 停止後不跑基準執行檔、不跑 B、最後一行 `REGRESS SKIP … 已停止（SIGTERM）`；(b) 改 Claude 設定後群組停止 → `REGRESS FAIL … HOME-GUARD 中止於 A`、報告 `A（FAIL，exit 86）`、triage 單寫出。舊 head 跑新測試 FAILED (failures=2)；只修第 1 項時 (b) 仍 FAIL（實測證實子 shell 取到 143）。test_regress* 69 OK；bash_lint、module_lint、doc-refs 334 OK。
