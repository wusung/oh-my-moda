**Task ID:** D-193
**PR:** #710 https://github.com/wusung/oh-my-moda/pull/710
**分支：** D-193-swe-20262322
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-193-swe-20262322
**Head：** 5f56fbf63d0a0ac90f38c6d4f7c84c7d752fb510
**標題：** D-193: 萬用字元與變數的刪除目標視為關鍵路徑
**開立：** task_pr.py 2026-12-23 15:24:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

`rm`、`rmdir` 的下列目標改為關鍵路徑：default、acceptEdits 詢問（`-p` 拒絕），dontAsk 拒絕，allow 規則不能核准。依 REQ-289 FR-289-05 f-1、f-2 與 AC-289-09。

- **萬用字元（f-2）**：`logs/*/*`、`logs/a*/*`、`logs/*/`；`cd`、`pushd` 之後的相對目標 `*`、`a/*`；只有反斜線的目標。只看寫法，不看目前展開的結果，也不分有無引號。
- **變數（f-1 補充）**：`"$DIR"/*.log`、`"$DIR"/*/`、`"$DIR"/{a,b}`、`"$A/$B"`、`D=$PWD; rm -rf "$D"`。
- **已知的固定文字**：`D=sub; rm -rf "$D"/*` 不再誤判為關鍵路徑；代入實際內容判定，`D=/` 仍算。
- **判定時間**：連續 `cd` 到不存在的目錄時，候選目錄成倍增加（12 個 `cd` 需 7.8 秒）。現在上限為 32 個，超過時從嚴處理。

## 審查時請注意

- `tests/commands.rs` 有 4 個例子（`cd sub && rm -rf *` 等）由「一般」改為「關鍵路徑」，因為原斷言與 f-2 牴觸；沒有刪除例子。
- 依 lead 裁決，加引號的 `"logs/*/*"` 照 Claude Code 判為關鍵路徑（REQ-289 G 段實測），取代派工單做法第 2 點。CC 未實測的引號寫法從嚴，列在 `docs/notes/swe/D-193.md`。其他判定對引號的處理不變。
- `"${DIR:?}"/*/` 同時符合 f-1 的例外與 f-2，依 f-2 判為關鍵路徑（lead 已確認）。
- `-c` 內嵌腳本仍未涵蓋（D-194）；plan、auto、bypassPermissions 不變。
- 已併入 main（SA-321），`d135_protected_paths.rs` 的衝突保留兩邊的測試。

## 測試

- 本輪在本機執行：`cargo check --workspace --tests`、config crate（654 passed）、`d135_protected_paths`（8 passed）、`sa321_symlink_rules`（11 passed）、`module_lint.py`，全部通過。
- 完整 workspace 測試在上一輪（併入 SA-321 之前）通過；本輪由 CI 執行。
- 新增 `protected/tests/patterns.rs`（只呼叫判定函式），以及 `d135_protected_paths.rs` 的兩個端對端測試（使用只記錄引數的假 `rm`）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
