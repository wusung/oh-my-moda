**Task ID:** SA-355
**PR:** #839 https://github.com/wusung/oh-my-moda/pull/839
**分支：** SA-355-swe-20262389
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262389
**Head：** a1cf0e05f8c6debb3d430ebe4a88ad4a0ba81835
**標題：** SA-355: 核准詢問改為選單（B1）
**開立：** task_pr.py 2026-12-26 04:29:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-355

核准詢問由 `Allow this action? [y/n]:` 改為輸入列上方的選單，外觀與按鍵對齊 Claude Code。這是 B1，只有 `Yes`、`No`。**B2（不再詢問、切換模式）與 B3（附加說明、修改規則）沒有做。**

## 行為變更

- 以 `↑`／`↓`、Enter 或 `1`／`2` 回答；`y`、`n` 在選單上不再作用。
- 選 `No` 或按 Esc 會拒絕並中斷回合。只拒絕這一次、讓模型繼續時按 Ctrl+D。
- 視窗小於 20 欄或 10 列、`TERM=dumb` 或大小未知時，退回文字詢問；`n` 同樣中斷回合。

## 安全

- 詢問出現前輸入的字、貼上的內容、輸入列有草稿時的按鍵，都不會成為答案。
- 選項是「文字＋意義」的清單，不依編號判斷，B2 加選項不必改按鍵與版面。
- EOF、讀取失敗、中斷都視為拒絕；`-p`、非終端輸入、子代理與遠端控制的行為不變。

## 驗證

- 新測試 `sa355_approval_menu.rs` 11 項，在 PTY 執行真正的 ommd，以標記檔判斷命令有沒有執行。
- ui、agent、cli 全套測試通過；MODULE-LINT 通過。
- `ommd_screen.py` 判定 9 個實際畫面全部正確，包含「模型逐字重現選單但回合已結束 → idle」。
- 按鍵到畫面更新：1 行與 5000 行內容都是中位 0.5 ms，最大 0.7 ms（要求 100 ms 內）。
- 既有測試只改期待文字與按鍵，「沒有執行」「只詢問一次」的斷言不變；只驗權限政策的測試改走 `TERM=dumb` 的文字詢問。

`tests/acceptance/` 內比對舊文字的腳本沒有修改，清單在交接單，由 lead 轉 qa。

**已合入：** PR #839 89ca765f34d0f7cff46ac4376dab1e5fffc28088（pr_merge.py）
