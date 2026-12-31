**Task ID:** D-232
**PR:** #1101 https://github.com/wusung/oh-my-moda/pull/1101
**分支：** D-232-swe-20262779
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-232-swe-20262779
**Head：** ee22d2f0c4f8586ca24160971ab134bd5f9f2583
**標題：** markdown 與 Claude Code 對齊的細節
**開立：** task_pr.py 2026-12-31 20:28:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-232
**分支:** D-232-swe-20262779

互動模式的 markdown 顯示與 Claude Code 2.1.357 對齊，十項都以 100 欄與 40 欄實測比對。

| 項目 | 結果 |
|---|---|
| 段落行首的半形空白 | 保留；標題不保留 |
| Tab | 停在 8 的倍數，表格與 HTML 區塊相同 |
| 連結文字就是網址 | 只顯示一次；圖片、大小寫不同與其他協定照舊 |
| 項目內引用之後的下一個項目 | 不空列 |
| 由 0 開始的巢狀清單 | 整個清單用數字 |
| `&#+160;` | 原樣顯示 |
| 外層符號後的 Tab | 依原文欄位計算縮排 |
| 表格儲存格的全形空白 | 不改：Claude Code 也會去掉；補測試 |
| 中斷列 | 之後空一列 |
| 折行 | 只在空白處換列，超過整列的文字才切開 |

**既有測試的期望值改了兩處**，都是上表的預定改變：

- `details::a_tab_after_the_list_marker`：項目內段落多出的行首空白現在會保留。
- `hostile::tabs_in_cells_keep_the_borders_aligned`：儲存格內的 Tab 由 4 格改為停在 8 的倍數，與 Claude Code 的表格輸出相同。

Commit `ee22d2f0c`：

- oh-my-moda-cli `--lib`：318 項通過（run 52962132586）
- oh-my-moda-cli `d232_`：1 項通過（run 52962403172）
- oh-my-moda-cli `d213_`：7 項通過（run 52962666618）
- oh-my-moda-cli `d224_`：2 項通過（run 52962969495）
- oh-my-moda-cli `d200_`：8 項通過（run 52963260956）
- oh-my-moda-cli `d217_`：13 項通過（run 52963521852）
- oh-my-moda-cli `d236_`：8 項通過（run 52963815546）
- oh-my-moda-cli `d188_`：9 項通過（run 52964080912）
- oh-my-moda-cli `sa210_`：26 項通過（run 52964374106）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1101 f81e73464f171bee71cc5655728f594e0471155e（pr_merge.py）
