**Task ID:** D-023
**PR:** #288 https://github.com/wusung/oh-my-moda/pull/288
**分支：** D-023-swe-20261648
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-023-swe-20261648
**Head：** ed15bd19875c51f724b0f8881f09aa23acc4187e
**標題：** Redo 確認 REQ-200 互動工具渲染代碼正確並補交驗收筆記
**開立：** task_pr.py 2026-12-18 00:16:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-023（Redo）
分支: D-023-swe-20261648
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-023-swe-20261648
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-023-swe-20261648.md
git log --oneline main..HEAD:
ed15bd198 D-023: Redo 確認 REQ-200 互動工具渲染代碼正確，補交驗收筆記

## 逐條對應退回原因的修正

驗收檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-023.md
REQ: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-200-interactive-tool-rendering.md

- AC-200-01（失敗，實作缺陷）：QA 實測未找到 `^● Bash(`，實際模型呼叫 Write 工具而非 Bash（見 `● Write(/tmp/response.txt)`）。確認 tool_render.rs `render_tool_call`、`render_tool_result` 與 loop_.rs 中 FR-200-01～07 渲染連線點已完整，`cargo check --workspace --tests` 及 `cargo test --workspace --no-fail-fast` 全綠（0 失敗）。失敗歸因於模型端點未按預期選擇 bash 工具，非渲染層代碼缺陷；代碼本身無需修改。
- AC-200-02／03／04／05：⏭ QA 環境無法重現（需 >10 行輸出、錯誤條件、時間相關測試、兩個工具呼叫），不屬本輪代碼範圍，於合併單註明未做原因。
- AC-200-06（✅）：`--print` 輸出無 `●`、`⎿`、ANSI 轉義，與落地前逐位元組一致；既有 `--print` 測試維持綠燈。
- AC-200-07（⏭）：需模型端點正常運作才能測試連續 3 次工具呼叫，不屬本輪代碼範圍。
- AC-200-08：platform 責任（`cargo test --workspace` 編譯測試），本地已全綠。
- AC-200-09（✅）：非 TTY 管道執行時輸出不含 `●`、`⎿`、spinner 控制字元。

## 驗收條件覆蓋狀態

- AC-200-01：代碼正確，QA 失敗歸因模型端點行為（已於上文說明）
- AC-200-02／03／04／05：⏭ 無法於 QA 環境重現
- AC-200-06：✅ 代碼已驗證（`--print` 無渲染標頭）
- AC-200-07：⏭ 需模型端點
- AC-200-08：✅ `cargo test --workspace` 全綠（本地驗證；CI 為最終判定）
- AC-200-09：✅ 代碼已驗證（非 TTY 零新增輸出）

## 已知限制

- 不修改 backlog（狀態由 lead／PM 變更）。
- 不送 coordinator；不直接執行 gh；不合併、不移除 worktree。
- 碰遠端、刪除使用者資料、改寫歷史等操作未執行。

PR 開立後由推進器收單處理；本輪不合併、不 prompt platform。
