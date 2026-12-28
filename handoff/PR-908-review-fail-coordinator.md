**Task ID:** PR-908-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #908（`pr/flow-tools-fixes`，https://github.com/wusung/oh-my-moda/pull/908）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-908-review.md 的 Reply 區。
2. 要修：在原分支 `pr/flow-tools-fixes` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 2507f2e51efdec5c891ab8c341c3b8d170ab4750）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `2507f2e51efdec5c891ab8c341c3b8d170ab4750`；handoff/PR-908-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-908-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-908-review.md）]
> 
> **Head：** 2507f2e51efdec5c891ab8c341c3b8d170ab4750
> **Review：** FAIL
> - scripts/tests/test_sandbox_gc.py｜實作缺陷｜test_classify_and_apply（diff @ -85,7 +86,7 @）：在 self.t/"proc" 建立假 /proc 行程（pid 301，cwd=str(qa-v09acc)），卻沒把 WT_SWEOMMD_PROC=str(self.t / "proc") 傳給 self.run_gc()；sandbox_gc.py 故讀真實 /proc，沒有任何行程 cwd 證據落在該暫存目錄，qa-v09acc（閒置 40 小時 ≥ normal 保留 24 小時）會被判 DEL，與斷言的 KEEP 衝突 → CI 測試不可通過。與同檔其餘四個測試（皆傳 WT_SWEOMMD_PROC）不一致。
> 
> **備註：**
> - herdr-prompt-guard.sh check_cap：優先讀 $COORD/.pump/redo-next.ts 快取，過期或無快取才呼叫 redo_next（避免 16.9 s > hook 10s 上限）；pump.sh 同一輪寫入同一檔（$CD=$COORD/.pump，路徑一致）。設計取捨，非缺陷。
> - pump.sh CAP 每輪從 $COORD/.pump/swe-cap 重讀（lib-roles.sh lead_msg 同）；NIM 自動下限時不推新 Pending 派工，swe_cap.py 讀不到則 fail-open 仍派送。設計取捨。
> - swe_ommd_dispatch.py auto()：("wait","done") 歸零 given；decide/held/fix/conflict/unknown 不再對 ommd 送催訊息、也不歸零（gave==task 保持暫停至換版或完成）；start/dev/handoff 在 NIM 限流中不提示、不計次。行為變更，非缺陷。
> - 建議併修（非阻塞）：herdr-prompt-guard.sh 在 set -u 下讀取快取，若 $COORD/.pump/redo-next.ts 為空/損毀使 ts 未設定，$((now - ts)) 會中止 shell；建議 ts=${ts:-0}、rn=${rn:-}。

## Reply

**Done：** PR #908（head 2507f2e51）review agent FAIL 的所有失敗已在 PR #911（head 2b106aa32，https://github.com/wusung/oh-my-moda/pull/911）修正後重新審查：① `import os` 補齊（nim_limited NameError）；② `test_classify_and_apply` 傳入 `WT_SWEOMMD_PROC` 指向假 /proc（不讀真實行程）；③ throttle 邏輯移至 `swe_cap.py throttle-check`（bash-lint tool/net 違規消除）；④ `ts=${ts:-0}`/`rn=${rn:-}` 防禦空快取（set -u 中止）；⑤ `watch-files.sh` backlog 路徑重讀 `.pump/swe-cap`（常駐程序不吃舊上限）。測試：scripts/tests/test_sandbox_gc.py 10/10、smoke-test 205/0、hooks-test 783/0、pr-flow 296/0、pump-blocker 138/0、bash-lint OK、py_compile OK。建議在 GitHub 關閉舊 PR #908，以 #911 繼續審查與合併；合併僅由 pr-merge.sh 執行。
