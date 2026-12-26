**Task ID:** D-289
**PR:** #846 https://github.com/wusung/oh-my-moda/pull/846
**分支：** D-289-swe-20262462
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462
**Head：** 1a0716ed1b293396fc21dc4e801e09fb5b30372e
**標題：** D-289: Bash 重定向不得寫入其他 worktree
**開立：** task_pr.py 2026-12-26 10:11:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題

Bash 寫入隔離只取命令中第一個絕對路徑 token；沒有時以整串命令判定。結果：

- `echo x > l_rel`（相對路徑經連結指向 w2）→ 允許（相對路徑沒有絕對 token）
- `echo x > /w1/l_abs; echo RC=$?`（QA #22 原命令）→ 允許：分號黏在第一個絕對 token 上，變成不存在的路徑 `/w1/l_abs;`，判為非連結
- `echo x >l`、`echo x 2>l`、`sh -c 'echo x > l'`、`eval`、`T=l; echo x > $T` 等 → 允許

修正前實跑（同一組連結，cwd=w1）：QA 原命令、相對重定向、無空白重定向、`2>`、`sh -c`、變數等 9 種寫法 `denied=false`；只有無分號的絕對重定向與部分絕對路徑 `tee`／`cp`／`mv`／`rm`／`touch` 因第一個 token 碰巧正確而 `denied=true`。

## 修正

- 新增 `worktree_access/bash_targets.rs`：以 shell 語法切出所有寫入目標（重定向各形式、tee、cp、mv、ln、rm、touch、mkdir、install、dd of=、git／cargo 路徑選項、find -delete／-exec／-fprint、sh -c、eval、xargs、`$(…)`、反引號）。引號、跳脫、註解、here-doc 內容不視為命令。
- 每個目標經既有 `location::destination()` 解析後判定；拒絕訊息沿用既有格式。
- fail-closed：目標含變數、命令替換、萬用字元、無法解析的 `~user`、`cd` 之後的相對路徑，且會話在 linked worktree 內 → 拒絕。
- 不變：Write、Edit 判定；D-034；D-250。
- 不涵蓋：直譯器內部寫檔（python、node…）仍回到一般權限流程（D-032），與修正前相同。

## 測試

- `bash_targets/tests.rs`（新增 16 個測試）：各寫法的目標解析、引號與跳脫、here-doc、wrapper、巢狀 shell、展開、cd、深度上限。
- `worktree_access/tests.rs::test_bash_write_through_link_to_other_worktree_denied`：絕對、相對、兩層連結 × 寫法 15 種 + 變數／命令替換 2 種，全部拒絕；寫入本 worktree 的 `own.txt`／`./own.txt` 15 種寫法全部允許。修正前此測試失敗於 `echo x > l_rel`。
- `cargo check --workspace --tests`：exit 0。
- `cargo test --workspace --no-fail-fast`：4796 passed；1 failed（`sa355_approval_menu::keys_that_approve`，全量負載下逾時「等不到第 2 個請求」）。該測試單獨重跑 3 次皆 11/11 通過，判定為計時波動，與本變更無關（本變更只在 linked worktree 內生效；該測試不在 worktree 內）。
- `scripts/py/module_lint.py`：`MODULE-LINT OK 1060`。

## 未覆蓋

- 未以已部署執行檔實跑 QA 的 `tests/acceptance/D-235.sh`（交 qa 重跑 #22 與 AC-189-22）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
