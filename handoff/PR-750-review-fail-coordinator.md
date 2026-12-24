**Task ID:** PR-750-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #750（`pr/docs-inner-guard`，https://github.com/wusung/oh-my-moda/pull/750）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-750-review.md 的 Reply 區。
2. 要修：在原分支 `pr/docs-inner-guard` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 5d00540087a23399d0bdfe4343f19a817c03f24a）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `5d00540087a23399d0bdfe4343f19a817c03f24a`；handoff/PR-750-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-750-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-750-review.md）]
> 
> **Head：** 5d00540087a23399d0bdfe4343f19a817c03f24a
> **Review：** FAIL
> - scripts/py/inner_docs_guard.py｜實作缺陷｜`_segments` 先把換行換成 ` ; ` 再交給 `shlex.shlex`，但沒有關掉預設的 `commenters='#'`：遇到引號外的 `#` 會 `readline()` 讀掉剩餘全部輸入（換行已不存在），其後所有指令都不檢查且不報錯。例：`# 寫筆記⏎echo x > <R>/oh-my-moda/docs/notes/swe/A.md` 放行；`${x#y}`、`PR#750` 之後的指令同樣漏掉。註解須在換行還在時逐行處理，字中的 `#` 不算註解；請補「首行註解＋次行寫入」與「字中 #」的測試。
> - scripts/py/inner_docs_guard.py｜實作缺陷｜`_args` 沒有正確去掉帶檔案描述子的重導向，cp／mv／install／ln／rsync／git mv 的目的地（取最後一個參數）因此判錯：`cp /tmp/a.md <內層>/B.md 2>/dev/null` 切成 `2`、`>`、`/dev/null`，留下 `2` 當目的地；`… 2>&1` 切成 `2`、`>&`、`1`，`>&` 不符合 `set(t) <= set("<>")`，目的地變成 `1`。兩者都放行，與 guards.md 宣稱擋 cp／mv 目標不符。同一判斷也使 `&> <內層>/A.md`、`>| <內層>/A.md` 漏擋。請補這幾種寫法的測試。
> 
> 判定依據：讀 PR.diff 全文，並對照 /usr/lib/python3.14/shlex.py 的 `read_token` 靜態推導；review tab 沒有 Bash，以上例子未實際執行。這兩種寫法（首行註解、結尾 `2>&1`）在 agent 的 Bash 指令中常見，不屬檔頭列出的已知限制（變數組路徑、腳本內寫檔）。git pre-commit 與 task_guard 規則 6 仍會在 commit／合併前擋下，所以影響是寫入前這一層失效，不會直接合入 main。
> 
> 其餘核對沒有發現問題：Write／Edit 路徑判斷、pre-commit 的 staged 檢查與合併中例外、task_guard 規則 6、swe-fix／swe-redo 的絕對路徑 pathspec、pr_pump 訊息、reference 檔同步；qa/audit 的讀取端（lib-roles.sh、work_audit.py、swe-redo-start.sh）確實兩層都找。checks.md 的疑似憑證為 guards.md 既有的路徑說明，以及 hooks-test.sh 中本 PR 未改動的行，不是本 PR 新增的憑證。

## 退回（head 3ca52d56baeb420e1a08da586a75b39b412bd673）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `5d00540087a23399d0bdfe4343f19a817c03f24a`；handoff/PR-750-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-750-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `3ca52d56baeb420e1a08da586a75b39b412bd673`；handoff/PR-750-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-750-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-750-review.md）]
> 
> **Head：** 3ca52d56baeb420e1a08da586a75b39b412bd673
> **Review：** FAIL
> - scripts/py/inner_docs_guard.py｜實作缺陷｜`_clean` 沒有處理引號外的續行（`\`＋換行）：反斜線分支把兩個字元原樣留下，`shlex`（posix）再把它解成內容為換行字元的 token，不是空白。結果指令名或 cp／mv 目的地判錯，不報錯直接放行：(1) `cd <WT>/oh-my-moda && \⏎  cp /tmp/a.md docs/notes/swe/A.md` 的指令名變成換行字元，cp／mv／touch／mkdir／tee 都不檢查，`cd` 接在續行後也不會更新 cwd；(2) `cp /tmp/a.md <內層>/B.md \⏎  && ls` 或 `… \⏎  2>/dev/null` 的最後一個參數變成換行字元，被當成目的地。這是常見的多行寫法，與 guards.md 宣稱擋 cp／mv／touch／mkdir 目標不符。請在 `_clean` 把引號外與雙引號內的 `\`＋換行整個去掉（單引號內保留；lib-hook.sh 的正規化也去掉續行），並補上述寫法的測試。
> 
> 以上為讀程式碼並對照 /usr/lib/python3.14/shlex.py 推演的結果，未實際執行（本 tab 沒有 Bash）。git pre-commit 與 task_guard 規則 6 仍會在 commit／合併前擋下這些檔案，影響限於 hook 這一層。
> 
> 前一輪的兩項（註解與字中 `#`、帶 fd 的重導向與 `&>`／`>|`）已修正，並有對應測試。其餘核對無問題：task_guard 規則 6 用的 diff_entries 帶 `--no-renames`；pre-commit 的合併／cherry-pick 例外；guards.md 對 PR_AUTO_REASONS 的說明與 pr_policy.py 一致；修正單／Redo 單的筆記路徑與 commit 路徑一致；自動檢查列的 moda-master-key 是既有說明文字與測試中的路徑字樣，未見憑證值。
> 
> 順帶一提（不列為退回原因）：`RE_HEREDOC` 會把 `<<<"abc"`／`<<<abc` 這類 here-string 誤認為 heredoc，其後各行都不檢查；可在同一次修正加上排除 `<<<`。

## 退回（head e5e798b84e7577819725d49a135f4c89403c4361）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `5d00540087a23399d0bdfe4343f19a817c03f24a`；handoff/PR-750-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-750-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `3ca52d56baeb420e1a08da586a75b39b412bd673`；handoff/PR-750-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-750-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `e5e798b84e7577819725d49a135f4c89403c4361`；handoff/PR-750-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-750-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-750-review.md）]
> **Head：** e5e798b84e7577819725d49a135f4c89403c4361
> **Review：** FAIL
> - scripts/py/inner_docs_guard.py｜實作缺陷｜`_clean` 認不出「第二行起、行首的 #」註解：換行時 `c = " ; "` 以三字元字串整個 append 進 out，下一個 `#` 判斷 `out[-1].isspace() or out[-1] in OPS` 時 out[-1] 是 `" ; "`，兩者皆 False，註解不會去掉（只有整段第一行、有縮排或同行空白後的 # 才認得）。後果一（漏擋）：`ls⏎# don't⏎cp /tmp/a.md <內層 notes>/B.md` 的撇號被當成開引號，shlex 拋 ValueError、`_segments` 回 None，只剩重導向比對，cp／mv／touch／mkdir／tee 全部漏擋。後果二（誤擋）：`ls⏎# echo x > <內層 notes>/A.md` 只是註解卻被當成重導向擋下。commit 412f29140 宣稱已修註解解析，`_clean` docstring 也寫「去掉註解（字首的 #，到行尾）」，但最常見的寫法未涵蓋；現有測試的註解都在第一行，所以沒抓到。建議：換行改為 `out.extend(" ; ")`（或判斷用 `out[-1][-1]`），並在 test_bash_comment_and_fd_redirect_denied、test_bash_comment_only_allowed 各補上述一例。
> 
> 以上由讀碼推得（review tab 沒有 Bash，未實際執行）。其餘核對：pre-commit、task_guard 規則 6、path-typo-guard 的呼叫與 fail-closed 處理、swe-fix／swe-redo 的筆記路徑與 N1 測試、guards.md 的 PR_AUTO_REASONS 說明與 pr_policy.py 一致，未見缺陷；checks.md 的疑似憑證是既有的路徑字樣，不是憑證值。
> 
> 不擋合併、可一併處理：`RE_HEREDOC` 會把 `$((1<<n))` 與引號內的 `<<EOF` 當成 heredoc，之後各行都不檢查；`staged` 以 REVERT_HEAD 本身查檔，還原「刪除或移出內層檔」的 commit 時檔案只在 REVERT_HEAD 的父 commit，會被當成新增而擋下。兩者都少見，前者另有 pre-commit 把關。

## Reply

### Done（coordinator 2026-12-24 08:35:09）
已重推，新 head 3ca52d56b（修正 412f29140＋合入 main，無衝突；POLICY auto，無衝突標記）。inner_docs_guard.py：新增 `_clean()` 在換行轉 `;` 前逐字掃描，引號外字首 `#` 才算註解（到行尾），字中 `#`（`PR#750`、`${x#y}`）不算；shlex 關掉 commenters。重導向前的 fd 編號（`2>`、`1>>`）先去掉；`_is_redir` 涵蓋 `>&`、`&>`、`&>>`、`>|`，cp／mv 目的地不再被 `2>/dev/null`、`2>&1` 吃掉；`>&` 後接 fd 編號或 `-` 不算寫入目標。新增 test_bash_comment_and_fd_redirect_denied（12 種寫法，舊程式 FAIL）、test_bash_comment_only_allowed（6 種放行）。test_*guard* OK、hooks-test 725、pump-blocker 145、bash_lint、module_lint、doc-refs 334 OK。

**Done（coordinator 2026-12-24 10:20:43，第 3 輪）：** 已重推 head e5e798b84（已合入 main，無衝突；POLICY auto，無衝突標記）。`_clean` 開頭先處理續行：引號外與雙引號內的 `\`＋換行整個去掉（單引號內保留）；`RE_HEREDOC` 加 `(?<!<)<<(?!<)` 排除 here-string。新增 test_bash_line_continuation_denied（8 種：cd＋續行＋cp、續行在目的地後、續行接 2>/dev/null、touch／mkdir 續行、雙引號內續行、`<<<abc`、`<<<"abc"` 後寫入）與 test_bash_line_continuation_allowed（3 種），舊程式 FAIL。test_*guard* OK、bash_lint、module_lint、doc-refs 334 OK；hooks-test 722/725，失敗 3 項皆為已知高負載效能案例（600 段 3381ms、50 MB transcript 4.98s／6.68s），與本修正無關。

**Done（coordinator 2026-12-24 11:16:07）：** 第 4 輪修正已重推 head af5391613。`_clean` 換行改逐字放入 " ; "，第二行起行首 # 認得是註解（撇號註解不再讓 shlex 失敗而漏擋；註解內的重導向不再誤擋）；RE_HEREDOC 排除前一字是數字或 ) 的 <<（$((1<<n))）。測試補 4 例（ls⏎# don't⏎cp…、$((1<<n))⏎touch… 應擋；ls⏎# echo x > …、縮排註解 touch 應放行），舊程式 2 個測試 FAIL。test_inner_docs_guard 16 OK、bash_lint、module_lint、doc-refs 334、hooks-test 725 PASS。REVERT_HEAD 父 commit 一項未改（少見，另行處理）。
