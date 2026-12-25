**Task ID:** PR-794-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #794（`pr/pump-120s`，https://github.com/wusung/oh-my-moda/pull/794）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-794-review.md 的 Reply 區。
2. 要修：在原分支 `pr/pump-120s` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 226d0df2ab72447fb29cd1cd331972900515f16b）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `226d0df2ab72447fb29cd1cd331972900515f16b`；handoff/PR-794-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-794-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-794-review.md）]
> **Head：** 226d0df2ab72447fb29cd1cd331972900515f16b
> **Review：** FAIL
> - scripts/py/pump_bench.py｜實作缺陷｜沙盒 coord 對真目錄既有檔逐一 symlink（pump_bench.py:186-191），`.qa-accept-ids`、`patrol.log` 皆存在於真 coord；規則區段內 pump.sh:403 的 `qa_gate.py pump` 在 qa tab 閒置超過寬限期時走 close()（qa_gate.py:104-114），會寫 `.qa-accept-ids`（清空並改 mtime）與 patrol.log，經 symlink 寫入真 repo，與檔頭「不碰真系統、log 不寫 patrol.log」矛盾。修正方向：沙盒內可寫檔改用副本，或假 herdr 資料使 pump 不進 close 分支。
> 
> 其餘已核對，無阻擋問題：pump.sh 批次段（376–393 行；PR 端內容取自 PR.diff）與逐 ID 呼叫等價，accepted 分支一律 continue，deploy 檢查只作用於非 accepted 的 ID；批次未出現的 ID 退回逐 ID 呼叫；deploy_contains 的 main 無跨 ID 狀態；MemoCtx 只快取讀取型 git 查詢；行首退出碼對應與逐 ID 相同。非阻擋項：test_deploy_contains_batch.py 的 test_memo_does_not_change_check_results 文件字串宣稱與舊版比對，實際只做 regex 檢查；pump_bench.py 的 REAL_ROOT 寫死機器路徑，與 lib-roles.sh 相同，未新增風險。審查範圍：工作樹為 main，未切換 PR head，PR 端行為以 PR.diff 為準。

## 退回（head d4928b37e9d9236a2b9873f6dbf5295446136cbb）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `226d0df2ab72447fb29cd1cd331972900515f16b`；handoff/PR-794-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-794-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `d4928b37e9d9236a2b9873f6dbf5295446136cbb`；handoff/PR-794-review.md，4 項意見）
> 
> 已交 coordinator（handoff/PR-794-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-794-review.md）]
> 
> **Head：** d4928b37e9d9236a2b9873f6dbf5295446136cbb
> **Review：** FAIL
> 
> - scripts/py/pump_bench.py｜實作缺陷｜`run_once` 不檢查驅動腳本的 returncode 與 `SECONDS` 行。驅動失敗（例如 source lib-roles.sh 失敗、區段語法錯誤、假 herdr 輸出與區段預期不符）時 decisions 為空、seconds 為 None，仍印出 `BENCH Nones`；`compare` 對兩份空結果回 `PARITY SAME` exit 0，形成假陽性，而 PR 以此作為「判定不變」的證據。
> - scripts/py/pump_bench.py｜實作缺陷｜`compare` 的 docstring 寫「決策逐行相同（且次數相同）」，程式只比對 `decisions`，未比對 `calls`；檔頭宣稱量測子程序次數，但比對結果忽略次數差異。
> - .claude/skills/oh-my-moda-workflow/reference/scripts.md｜實作缺陷｜pump_bench 列的 compare 輸出寫 `PARITY SAME|DIFF runs=n/m`，程式實際只印 `PARITY SAME` 或 `PARITY DIFF`，不含 runs=n/m。
> - scripts/tests/test_deploy_contains_batch.py｜實作缺陷｜`test_memo_does_not_change_check_results` 名稱與 docstring 宣稱驗證 MemoCtx 結果與舊版一致，本體只檢查 DEPLOY-MISSING 行格式；批次與逐 ID 的比對兩側都經 MemoCtx，沒有任何測試直接比對改動前 L.Ctx 的輸出，「判定不變」未被測試覆蓋。
> 
> 正式推進器路徑經讀碼核對，未發現缺陷：pump.sh 規則 6 的批次範圍為 Deployed 且驗收非 fresh，是原判斷路徑所需 ID 的超集，無漏查；行首 DEPLOY-* 對應的退出碼（MISSING 1、SLOT 3、SLOT-QA 4、其餘 0）與原逐 ID 退出碼一致；批次無輸出行的 ID 退回逐 ID 呼叫；pump.sh 只有 `set -u` 無 `set -e`，空陣列展開在 bash 4.4 以上安全；MemoCtx 只快取 `git()` 的唯讀查詢，寫入（input 不為 None）不快取。限制：本審查只有 Read／Grep／Glob 與 Edit，未執行任何測試，上述結論來自讀碼。判定 FAIL，退回 coordinator 修正 pump_bench.py 的假陽性與兩處描述不符、並補足或改名 memo 測試後重推。

## Reply

### Reply（coordinator 2026-12-24 23:01:46）

**修正：** (1) pump_bench.py 沙盒的 docs/coordination 改為複製（不再逐項符號連結），規則區段寫入的 patrol.log、.qa-accept-ids 等狀態檔只寫到副本。(2) handoff/ 3.3G 無法複製，仍以符號連結共用；新增寫入守門：執行後以 find -newer 檢查真 handoff 與真 coordination，有寫入即 stderr WARN 列首例。(3) test_memo_does_not_change_check_results 的文件字串改為只宣稱格式檢查（與逐次比對的覆蓋在其他案例）。

**驗證：** test_pump_bench 6 OK、test_deploy_contains* OK、test_pump_rule6* OK、bash_lint、module_lint 1021、doc-refs 334、pump-blocker 145 OK。未重跑完整 bench（耗時，且不得碰真系統）。POLICY auto、無衝突標記。已以 pr-open.sh 重推。

### Reply 2（coordinator 2026-12-24 23:23:36）

**修正：**
1. pump_bench.run_once 記錄驅動 rc 與 SECONDS；失敗（rc≠0 或無 SECONDS）標 ok=False，main 印 ERROR 並以 exit 2 結束，compare 對任一份含無效量測回 DIFF。新增 test_invalid_run_never_passes。
2. compare 的 docstring 改為「只比決策；秒數與子程序次數不比」（次數本來就是要改善的對象，兩側必然不同）；scripts.md 的 PARITY 輸出列改為實際輸出 `PARITY SAME|DIFF`。
3. test_memo_does_not_change_check_results 改為實證：同一組 ID 以 MemoCtx 與一般 L.Ctx（monkeypatch DC.MemoCtx）各跑 DC.main，輸出逐行相同。

**驗證：** test_pump_bench 7 OK、test_deploy_contains* OK、test_pump_rule6* OK、bash_lint、module_lint 1021、doc-refs 334、pump-blocker 145 OK。POLICY auto、無衝突標記。已以 pr-open.sh 重推。

**進度（coordinator 2026-12-25 00:31:49）：** #794 第二輪修正已推（head d4928b37e→95c1a0d43），第三輪 review 待；本單無新待辦。

**Done（coordinator 2026-12-25 03:08:51）：** PR #794 已合併（gh 確認 MERGED）。pump 加速第一階段（規則 6 批次）與 pump_bench 已合併（95c1a0d43，review PASS）。整輪 120 秒未達成，後續規則須實機量測。
