**Task ID:** PR-452-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #452（`pr/regress-home-guard`，https://github.com/wusung/oh-my-moda/pull/452）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-452-review.md 的 Reply 區。
2. 要修：在原分支 `pr/regress-home-guard` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head bd363c43dbce46f7066146032faf56503e3c2189）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `bd363c43dbce46f7066146032faf56503e3c2189`；handoff/PR-452-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-452-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-452-review.md）]
> **Head：** bd363c43dbce46f7066146032faf56503e3c2189
> **Review：** FAIL
> - scripts/regress-acceptance.sh｜實作缺陷｜主跑回傳 86（腳本已改動 Claude Code 設定）時，第 332 行只設 r=FAIL、HGSTOP，仍進入第 334～339 行的失敗分類；任務已有 ACCEPTANCE PASS 且上一份報告未列（新任務，正是 SA-089 這類情況）時會呼叫 base_fails，用基準執行檔在真實 HOME 再跑一次同一支已知會破壞設定的腳本，第 340 行的 break 要到這之後才執行。結果與「命中即中止本輪、只偵測不寫」相反：使用者 ~/.claude.json／~/.claude/settings*.json 可能被再破壞一次（例如 Claude Code 在兩次執行之間補回的 projects 條目被第二次 purge 清掉）。修正：rc=86 時直接把該 id 加入 newfail 並 break，不進入 prevtxt／base_fails 分類；release-e2e 補一個「新任務＋BASEBIN 存在＋腳本改 Claude 設定 → 基準不重跑」的案例。
> 
> 其餘部分已核對：regress_home_guard.py 的快照（私有暫存、0600）、~/.claude.json 只在 projects 條目消失／信任旗標由 true 變非 true／檔案消失或非 JSON 時判為破壞性改動、Claude 設定不還原不搬移、~/.ommd/settings.json 以複本還原或把新建檔改名移開、憑證路徑排除清單、.regress-skip 解析與 SKIP 列，以及 lifecycle.md／scripts.md 的同步說明，都與 commit 宣稱一致。checks.md 標記的 test_regress_home_guard.py:125（master_key）只是假 HOME 內的測試路徑字串，不是憑證外洩。release-e2e 每個案例都用假 HOME，新增案例不會寫到真實 HOME。順帶提醒（不影響判定）：任何驗收腳本或 moda_env 自己以 exit 86 結束時，也會被當成 HOME-GUARD 中止。

## 退回（head e6117ff463781c7ea2e8c04d62c143ab417745c8）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `bd363c43dbce46f7066146032faf56503e3c2189`；handoff/PR-452-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-452-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `e6117ff463781c7ea2e8c04d62c143ab417745c8`；handoff/PR-452-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-452-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-452-review.md）]
> **Head：** e6117ff463781c7ea2e8c04d62c143ab417745c8
> **Review：** FAIL
> - scripts/regress-acceptance.sh｜實作缺陷｜主迴圈 rc=86（HOME-GUARD 命中 Claude Code 設定或可歸因新增路徑）時只設 HGSTOP，仍照常進入 `if [ "$r" != PASS ]` 的分類鏈；該任務已有 ACCEPTANCE PASS、基準報告未列且有 BASEBIN 時會走到 `base_fails "$s"`，用基準執行檔在新沙盒「再執行一次」剛被判定破壞使用者 Claude Code 設定的同一支腳本，之後才在第 470 行 break。這違反本 PR 宣稱的「命中即中止本輪」（scripts.md／lifecycle.md 同樣寫明）：以絕對路徑或非 $HOME 方式寫真 HOME 的腳本（e2e ZT-901 正是此型），以及列在 .regress-realhome 的腳本會對真 HOME 再造成一次破壞；第二次的快照取在第一次破壞之後，二次破壞（例如並行 session 剛補回的 projects 條目又被清掉）也比對不到。修正：rc=86 時跳過 base_fails（例：elif 條件前加 `[ -z "$HGSTOP" ] &&`，或 86 直接 `newfail+=` 後 break），並在 release-e2e.sh 補一個有 ACCEPTANCE PASS＋REGRESS_BASEBIN 的案例，驗證基準重跑沒有發生。
> 
> 其餘部分核對無誤：moda_env.py 的 MODA_ENV_CHILD_HOME 金鑰仍以真 HOME 讀取，子行程換 HOME、清 XDG_*、pop 掉變數本身，並檢查必須是已存在的絕對路徑；regress_home_guard.py 的 detect-only／ommd 還原／憑證檔排除／新增路徑歸因／假 HOME 清理都符合檔頭與 reference，測試涵蓋完整；base_fails 內 `[ $? = 86 ]` 取到的是命令替換的結束碼（正確）；HGSTOP 讓報告結尾不再是「新出現：無）」，release.sh:345 不會放行；lib-e2e.sh 會複製 scripts/py/*.py，e2e 可以跑到 guard；checks.md 標出的 moda-master-key 只是路徑與說明文字，不是憑證內容。reference 已同步更新。

## Reply

**Done（coordinator 2026-12-20）：** 已修正（rc=86 時 `base_fails` 開頭即 return 1，不以基準執行檔重跑），因 bash_lint 逐 commit 判違規改以單一 commit 重開為 PR #488（pr/regress-home-guard2）；#452 已關閉。
