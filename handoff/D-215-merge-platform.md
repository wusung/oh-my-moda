**Task ID:** D-215
**PR:** #733 https://github.com/wusung/oh-my-moda/pull/733
**分支：** D-215-swe-20262339
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-215-swe-20262339
**Head：** 94f093b87ab4a1db0e42537d1526c183e207ef22
**標題：** D-215: 工具呼叫的標頭、結果與差異照 Claude Code 呈現
**開立：** task_pr.py 2026-12-23 22:27:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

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

## 併入 main 後的調整

- **D-163（#661）**：標記重畫與動畫、詢問共用同一個鎖，詢問期間不寫入。
- **D-198（#715）**：重畫是相對游標的移動，底部區變高不影響位置；已加測試，涵蓋畫面未滿與已捲動兩種情況。
- **審查意見**：回合結束、失敗或中斷時重設標頭狀態，下一回合第一個標頭前不再多一列空白；已加多回合測試。

## 驗證

- 全部測試：245 個測試執行檔，3732 通過、2 失敗、8 略過（機器負載約 54，12 核）。兩項失敗：
  - `sa201_bracketed_paste_10_lines_submitted_once_in_full`：啟動 10 秒內沒有輸出；整檔單獨重跑 6 次都通過。
  - `replacing_five_thousand_lines_takes_less_than_a_second`：單獨跑 9 次，6 次通過、3 次超過 1 秒；CPU 時間 0.27～0.39 秒，本 PR 沒有改它的演算法。
- `cargo check --workspace --tests`、doctest 通過；`module_lint.py`：`MODULE-LINT OK 886`。
- D-023.sh、SA-200.sh：新舊執行檔各 17 項通過。
- `scripts/py/ommd_screen.py`：啟動後閒置、等待核准（兩次）、執行中、回合後閒置，在 100 欄與 40 欄都判讀正確。
- SA-201.sh（併入前）：新舊執行檔都是 12 項通過、4 項失敗，失敗項目相同，原因與本 PR 無關（按 Enter 前的佔位符沒有編號）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)


**已合入：** PR #733 04809cefdb66fabe76f85de819aadd62ed0acd7d（pr_merge.py）
