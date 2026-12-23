**Task ID:** D-135
**PR:** #696 https://github.com/wusung/oh-my-moda/pull/696
**分支：** D-135-swe-20262304
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-135-swe-20262304
**Head：** fc9e052ad700a6b1cf65bc7c981e53cc8f256e00
**標題：** D-135: 寫入受保護路徑與刪除關鍵路徑必須核准
**開立：** task_pr.py 2026-12-23 13:13:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-135
**分支：** D-135-swe-20262304
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-135-swe-20262304
**派工單：** handoff/D-135-swe-20262304.md；修正單 handoff/D-135-swe-20262312.md；裁決 handoff/D-135-fix2-rulings-lead.md

## 本次修正（上一輪 review FAIL）

退回原因：`rm`、`rmdir` 的目標只要含變數或命令替換就一律視為關鍵路徑，與 REQ-153 FR-153-26 不符。原派工單第 6 點把 Auto 專用的規定套到其他模式，lead 已裁決該點作廢，條文也已修訂（0986f9058）。

現在依 REQ-289 FR-289-05 f-1 分成兩種結果：

| 結果 | 寫法 | default、acceptEdits、dontAsk |
|---|---|---|
| `CriticalRemoval` | `"$DIR"/*`、`$DIR/`、沒有給值的 `"$1"/*`、`"$TMPDIR/mnt"`、`D=$(pwd); rm -rf "${D:?}"`、遞迴刪除 `"$(pwd)"`、`~/$(cmd)`、`"$HOME"`、`"$PWD"` | allow 不能核准 |
| `UnknownRemoval`（新增） | 其餘含變數或命令替換的目標，例如 `"$tmp"`、`sub/$D`、`"${DIR:?}"/*`、非遞迴的 `rm $(ls)` | 照一般規則：有 allow 就執行，沒有時與本 PR 之前相同 |

- 同一個命令有多個目標時，依序取關鍵路徑、受保護路徑、無法判斷：`rm -rf "$D" /` 是關鍵路徑，`rm -rf "$D" .git` 是受保護路徑。
- 新檔：`bash_script/expansion.rs`（展開的來源）、`protected/vars.rs`（命令內的變數設定）、`protected/unknown.rs`（f-1 的判定）。
- `docs/usage.md`：改列 f-1 的寫法，並提醒 allow `Bash(rm *)` 時 `rm -rf "$DIR"` 會直接執行。

**條文沒有明寫的處理，請審查時留意：**
- 變數後接第一層名稱，前面有其他固定文字時不算（`build/$D/tmp`）；變數後直接接 `/`、`/*` 則一律算（含 `sub/$D/*`）。
- `"$(pwd)"/*` 判為關鍵路徑，與 REQ-289 G 段的 CC 實測相同。
- 位置參數只有 `set -- <固定文字>` 算給值；函式內的 `$1` 當作沒有給值。
- 維持從嚴，REQ 沒有規定：命令解析失敗而出現 `rm`、`rmdir`；`cd` 目的地無法判斷後的相對路徑；`~user`、`$'…'`、`{a..z}`、改過 HOME 之後的 `~`。

**不在本 PR：** 萬用字元目標（D-193）、`sh -c` 腳本（D-194）、auto（D-133）、plan 與 bypassPermissions（D-136）。

## 整個 PR 的內容

寫入受保護路徑（`.git`、`.claude`、`.bashrc` 等）或刪除關鍵路徑（`/`、家目錄、工作目錄等）時：

| 模式 | 結果 |
|---|---|
| default、acceptEdits（含 accept） | 詢問；`-p` 拒絕 |
| dontAsk | 拒絕 |
| plan、auto、bypassPermissions | 不變 |

allow 規則與 `accept-program` 不能代替核准；deny、ask 仍優先。修改前，`decide()` 命中 allow 就放行，不看目標是什麼。

- `config/src/permission/protected*`：判定函式與清單，不含模式；`decide()` 在 deny、ask 之後、allow 之前套用。
- `config/src/bash_script*`：把複合命令、子 shell、heredoc、重新導向拆成各段命令。
- `agent/src/loop_/protected_paths*`、`cli/src/setup.rs`：計畫檔、scratchpad、記憶目錄的例外，以及啟動參數指定的額外受保護路徑。
- `fs_command.rs`、`command_path.rs`（#684 審查的兩點）：有 `POSIXLY_CORRECT` 時不自動放行；以目前使用者的實際權限判斷可否執行。
- `path_rules/protected.rs` 的清單移到 `permission/protected/names.rs`，與 D-148 共用。

## Commit

```
fc9e052ad D-135: 併入 main，loop_.rs 基準取較小值並下修為 1130
1282c0582 D-135: 刪除目標含變數或命令替換時，只有 REQ-289 f-1 的寫法算關鍵路徑
613abe19d D-135: 併入 main（只有文件與驗收腳本）
93ee316ec D-135: 併入 main
26dec70a7 D-135: 寫入受保護路徑與刪除關鍵路徑必須核准
```

## 測試

- 修正前，新增的 9 項測試全部失敗。
- `1282c0582`：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 2945 passed、0 failed、4 ignored。
- 併 main 後（`fc9e052ad`）：`cargo check --workspace --tests` 通過；config、agent、cli 測試 2752 passed、0 failed、4 ignored；`MODULE-LINT OK 724`。
- 含變數的刪除案例只驗證判定結果，沒有實際執行；例外是既有的 AC-153-12 `"$TEST_DIR"/*`，變數指向暫存目錄，且預期被拒絕。

## 驗收條件

AC-153-12；AC-289-09 的 f-1 全部與 f-3 的巢狀部分；清單逐項單測；plan、auto、bypassPermissions 結果不變；D-134、D-140、D-148、D-164 既有測試通過且斷言不刪減。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #696 2f487b7913b0cfb1c4a8f7eb783963b15a9617f9（pr_merge.py）
