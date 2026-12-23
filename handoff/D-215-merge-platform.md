**Task ID:** D-215
**PR:** #733 https://github.com/wusung/oh-my-moda/pull/733
**分支：** D-215-swe-20262339
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-215-swe-20262339
**Head：** 0e9ce95d618eaf024f5a497b46a53844275d0961
**標題：** D-215: 工具呼叫的標頭、結果與差異照 Claude Code 呈現
**開立：** task_pr.py 2026-12-23 21:44:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**大量刪除：** `tool_render.rs` 減少約 400 行，標頭、結果與檔內測試移到 `tool_render/` 的各檔並改寫；原有測試移到 `tool_render/tests.rs`，格式斷言依 REQ-315 更新。

## 目的

互動模式的工具呼叫照 Claude Code 呈現（REQ-315 FR-315-01、08、09，AC-315-13；REQ-200 FR-200-02）。

```
● Update(a.py)
  ⎿  Added 2 lines, removed 1 line
      1  x = 1
      2 -y = 2
      2 +y = 20
      3 +w = 4
      4  z = 3
```

## 改動

- **標頭**：名稱粗體，Edit 顯示為 `Update`；工作目錄內用相對路徑，外部或經符號連結指向外部時用絕對路徑；相鄰呼叫空一列。
- **標記**：執行中為次要色，結束後改為成功色或錯誤色。標頭之後有其他輸出、核准詢問、縮放，或底部區沒有啟用時不重畫，維持次要色。
- **結果**：第一列 `  ⎿  `，後續列縮排五格，適用錯誤、hook 提示與拒絕訊息；不再顯示 `{"success": true}`。
- **Write、Edit**：新檔顯示行數與前 3 行；修改顯示增刪行數與差異，最多 50 列。差異以執行前讀到的內容計算；超過 10 MB 或非 UTF-8 時只顯示說明。
- 顏色只從 `theme.rs` 取用，新增四個差異顏色。

送給模型的工具結果，以及 `-p`、stream-json 的 stdout 與改動前相同。

## 驗證

- 全部測試：3664 通過、0 失敗、8 略過（以 `cargo test --workspace --no-run` 建置後，平行執行各測試執行檔）；doctest 通過。
- `cargo check --workspace --tests` 通過；`module_lint.py`：`MODULE-LINT OK 877`。
- D-023.sh、SA-200.sh：新舊執行檔各 17 項通過。
- SA-201.sh：新舊執行檔都是 12 項通過、4 項失敗，失敗項目相同，原因與本 PR 無關（按 Enter 前的佔位符沒有編號）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**暫緩合併：** 與 #661（D-163，`tool_render.rs`）、#715（D-198，`bottom_bar.rs`）衝突，兩張先合；解除條件：兩張合入後本分支併入 main 並重推，由 lead 移除本行
