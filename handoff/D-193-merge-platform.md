**Task ID:** D-193
**PR:** #710 https://github.com/wusung/oh-my-moda/pull/710
**分支：** D-193-swe-20262322
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-193-swe-20262322
**Head：** 09e4e82f41a3040885d260f57a3e37952ae780e0
**標題：** D-193: 萬用字元與變數的刪除目標視為關鍵路徑
**開立：** task_pr.py 2026-12-23 16:30:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

`rm`、`rmdir` 的下列目標改為關鍵路徑：default、acceptEdits 詢問（`-p` 拒絕），dontAsk 拒絕，allow 規則不能核准。依 REQ-289 FR-289-05 f-1、f-2 與 AC-289-09。

- **萬用字元（f-2）**：`logs/*/*`、`logs/a*/*`、`logs/*/`；`cd`、`pushd` 之後的相對目標 `*`、`a/*`；只有反斜線的目標。只看寫法，不看目前展開的結果，也不分有無引號。
- **變數（f-1 補充）**：`"$DIR"/*.log`、`"$DIR"/*/`、`"$DIR"/{a,b}`、`"$A/$B"`、`D=$PWD; rm -rf "$D"`。
- **已知的固定文字**：`D=sub; rm -rf "$D"/*` 不再誤判為關鍵路徑；代入實際內容判定，`D=/` 仍算。
- **判定時間**：連續 `cd` 到不存在的目錄時，候選目錄成倍增加（12 個 `cd` 需 7.8 秒）。現在上限為 32 個，超過時從嚴處理。

## 本次修正（審查退回，commit `09e4e82f4`）

退回原因：`a && { b; D=sub; }; rm -rf "$D"/*` 變成可由 allow 規則放行。解析端丟掉了 `{`、`}`、`coproc`，判定端看不出命令在群組內，把 `D` 當成確定的固定文字。

- **解析端**（`bash_script.rs`）：保留大括號群組與 `coproc` 的範圍；結尾保留字與開頭成對比對。
- **判定端**（`protected/command.rs`、`vars.rs`）：群組內的變數、位置參數與 `cd` 都視為不一定生效；`coproc` 視為子 shell。
- **同類問題一起修**：
  - `D=sub && a & rm -rf "$D"/*`：整串都在背景執行，變數與目錄恢復成該串開始前的狀態。
  - `time { …; }` 內的命令原本沒有被檢查。
  - `case` 的樣式 `fi)` 原本被當成 `case` 結束。
- `cd` 在群組內的漏判是 main 既有的問題，這次一併修正。

## 審查時請注意

- `{ …; }` 即使沒有條件也從嚴，所以 `{ D=sub; }; rm -rf "$D"/*` 會是關鍵路徑（lead 已同意）。`D=sub; { rm -rf "$D"/*; }` 不受影響。
- `tests/commands.rs` 有 4 個例子（`cd sub && rm -rf *` 等）由「一般」改為「關鍵路徑」，因為原斷言與 f-2 牴觸；沒有刪除例子。這次修正沒有改動既有斷言。
- 依 lead 裁決，加引號的 `"logs/*/*"` 照 Claude Code 判為關鍵路徑（REQ-289 G 段實測），取代派工單做法第 2 點。CC 未實測的引號寫法從嚴，列在 `docs/notes/swe/D-193.md`。
- `"${DIR:?}"/*/` 同時符合 f-1 的例外與 f-2，依 f-2 判為關鍵路徑（lead 已確認）。
- `-c` 內嵌腳本仍未涵蓋（D-194）；plan、auto、bypassPermissions 不變。

## 測試

- 本輪在本機執行，全部通過：`cargo check --workspace --tests`、config crate（661 passed）、`d135_protected_paths`（8 passed）、`module_lint.py`。
- 本輪沒有在本機執行完整 workspace 測試，由 CI 執行（依 lead 指示）。
- 新增 `protected/tests/groups.rs`：審查列出的寫法、巢狀群組、`coproc`、背景執行、`cd`，以及不應受影響的寫法。修正前 7 個測試有 5 個失敗。

## Commit

Task ID D-193，分支 `D-193-swe-20262322`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-193-swe-20262322`

```
09e4e82f4 D-193: 大括號群組、coproc、背景命令內的變更不當成確定的狀態
5f56fbf63 D-193: 併入 main（SA-321），f-2 不分有無引號
06d132047 Merge branch 'main' into D-193-swe-20262322
1182dab54 D-193: 萬用字元與變數寫法的刪除目標視為關鍵路徑，並限制候選目錄數量
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #710 45908bdc6b37ebde0cafd7793e9efafee425c28a（pr_merge.py）
