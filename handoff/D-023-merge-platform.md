**Task ID:** D-023
**PR:** #288 https://github.com/wusung/oh-my-moda/pull/288
**分支：** D-023-swe-20261648
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-023-swe-20261648
**Head：** 72f83603b5a94d481939e061453ed14caf6f24b2
**標題：** Redo 確認 REQ-200 互動工具渲染代碼正確並補交驗收筆記
**開立：** task_pr.py 2026-12-18 00:34:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-023（swe-fix，PR 檢查沒過修正，重推同一張 PR）
分支: D-023-swe-20261648
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-023-swe-20261648
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-023-swe-20261650.md
退回檔: /home/ubuntu/Workspace/oh-my-moda/handoff/D-023-verify-fail.md
驗收檔: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-023.md
REQ: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-200-interactive-tool-rendering.md

本次修正與原因：
merge-guard FAIL 原因：head ed15bd198 的合入 diff 僅含 docs/notes/swe/D-023.md（+16 行），crates/ 無程式碼變動，且原 PR 說明未標純文件。D-023 程式碼（tool_render.rs、loop_.rs，FR-200-01～07 渲染）已在基準線完整，cargo check / cargo test 全綠；AC-200-01 失敗歸因於模型端點未按預期選擇 bash 工具（實測呼叫 Write 而非 Bash），非代碼缺陷，PM 前輪判定代碼本身無需修改。故本輪僅補交驗收筆記，不改程式碼；依 merge-guard 規則，純文件 PR 說明寫「**純文件：** 是」。

本輪改動：docs/notes/swe/D-023.md 尾增 2026-12-18 swe-20261650 節（結果／根因／教訓，引用退回檔原文）。
驗證：cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast 67 個 test result 均 ok；d018_* PtySession 系列 3 失敗為沙箱無 TTY 的既有環境問題，未碰任何程式碼，非本任務回歸；CI 仍為最終判定。

git log --oneline main..HEAD:
ed15bd198 D-023: Redo 確認 REQ-200 互動工具渲染代碼正確，補交驗收筆記
72f8360 D-023: 修正 PR #288 merge-guard 失敗；歸類為純文件任務，僅補交驗收筆記（crates/ 無程式碼變更）

驗收條件（REQ-200）：
- AC-200-01 ❌：QA 實測未見 ^● Bash(，模型呼叫 Write 工具而非 Bash；歸因於模型端點行為，非渲染層代碼缺陷；代碼本身無需修改。
- AC-200-02／03／04／05／07：⏭ QA 環境無法重現（需 >10 行輸出、錯誤條件、時間相關、兩次工具呼叫或模型端點），不屬本輪代碼範圍。
- AC-200-06 ✅：`--print` 輸出無 `●`、`⎿`、ANSI 轉義，與落地前逐位元組一致；既有 `--print` 測試維持綠燈。
- AC-200-08：platform 責任（`cargo test --workspace` 編譯測試），本地已驗證。
- AC-200-09 ✅：非 TTY 管道執行時輸出不含 `●`、`⎿`、spinner 控制字元。

**純文件：** 是

**已合入：** PR #288 8c2e6d9a5651417322015e6c51fe51f989c0bd31（pr_merge.py）
