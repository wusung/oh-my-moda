**Task ID:** PR-910-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #910（`pr/flow-tools-clean`，https://github.com/wusung/oh-my-moda/pull/910）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-910-review.md 的 Reply 區。
2. 要修：在原分支 `pr/flow-tools-clean` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head c87be815975da85b8a3517f35746635dcd94baa5）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `c87be815975da85b8a3517f35746635dcd94baa5`；handoff/PR-910-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-910-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-910-review.md）]
> 
> **Head：** c87be815975da85b8a3517f35746635dcd94baa5
> **Review：** FAIL
> - scripts/py/swe_ommd_dispatch.py｜實作缺陷｜auto() 新增 `else`（start/dev/handoff）分支：`st.update(gave=task, given=st.get("given", 0) + 1)` 縮排 16 空格，下一行 `tell(LEAD_PANE, …)` 縮排 20 空格，中間無 `if`／`for` 等複合語句標頭 → Python `IndentationError: unexpected indent`，模組無法編譯；輸入 `python3 -I scripts/py/swe_ommd_dispatch.py auto`（推進器每輪對閒置 swe-ommd 呼叫，見 pump.sh:63 與 roles.md swe-ommd 節）即失敗，swe-ommd 自動派工／續任務提示中斷（diff hunk `@@ -216,19 +228,31 @@` 最後一新行）。
> 
> **備註：**
> - scripts/hooks/herdr-prompt-guard.sh、scripts/lib-roles.sh、scripts/pump.sh、scripts/py/swe_cap.py、scripts/tests/test_sandbox_gc.py：改動與 commit 訊息相符（redo_next 300s 快取並回退、CAP 每輪重讀、throttle-check、swe-ommd 待完成／放棄行為、測試改用 fake_proc）；`redo-next.ts` 寫讀路徑一致（pump.sh `$CD=$COORD/.pump` 與 hook `$COORD/.pump/redo-next.ts`）；未見憑證外洩、備份／暫存檔、衝突標記或無關改動；pr_policy.py 未動，非資源類／策略面，PASS 後可由 platform 以腳本合併。
> - 修上述縮排時，順帶檢查 `tell(LEAD_PANE, …)` 是否應補回舊 code 的 `if not dry:` 守衛，否則 dry-run 會嘗試 herdr agent prompt（非 FAIL，建議併修）。

## Reply

**Done：** PR #910（head c87be8159）review agent FAIL 的內容已在 PR #911（head 2b106aa32，https://github.com/wusung/oh-my-moda/pull/911）修正後重新審查：① `import os` 補齊（nim_limited NameError）；② `test_classify_and_apply` 傳入 `WT_SWEOMMD_PROC` 指向假 /proc（不讀真實行程）；③ throttle 邏輯移至 `swe_cap.py throttle-check`（bash-lint tool/net 違規消除）；④ `ts=${ts:-0}`/`rn=${rn:-}` 防禦空快取（set -u 中止）；⑤ `watch-files.sh` backlog 路徑重讀 `.pump/swe-cap`（常駐程序不吃舊上限）；⑥ `swe_ommd_dispatch.py auto()` 已確認編譯正常、`py_compile OK`，`tell(LEAD_PANE, ...)` 已有 `if not dry:` 守衛。測試：scripts/tests/test_sandbox_gc.py 10/10、smoke-test 205/0、hooks-test 783/0、pr-flow 296/0、pump-blocker 138/0、bash-lint OK。建議在 GitHub 關閉舊 PR #910，以 #911 繼續審查與合併；合併僅由 pr-merge.sh 執行。
