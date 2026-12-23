**Task ID:** D-180
**PR:** #675 https://github.com/wusung/oh-my-moda/pull/675
**分支：** D-180-swe-20262288
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-180-swe-20262288
**Head：** 1a4474d5b390265bb9aa6933cd8d57df518bfebf
**標題：** D-180: 核准提示不得被終端控制字元偽裝
**開立：** task_pr.py 2026-12-23 08:42:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題
核准提示直接印出模型、設定檔或路徑中的文字。內容含終端控制序列、換行或大量空白時，畫面可以隱藏真正的命令，或顯示成另一則提示，使用者核准的不是自己看到的內容。

## 修正
- 新增 `prompt_text()`：控制、雙向與隱形字元以看得見的寫法顯示；多行內容完整顯示並縮排；依終端寬度自行折行，續行同樣縮排。
- 套用於工具核准（含 subagent）、分類器退回詢問、ExitPlanMode 計畫內容、進入與移除 worktree、專案 MCP 伺服器核准、ultrareview 信任詢問、`purge` 確認。
- 字元判斷與 `tool_render.rs` 共用一個述詞，工具標頭與結果的顯示不變。
- 只改顯示；執行的命令、規則比對、送給分類器與 prompt tool 的內容、紀錄都不變。

## 顯示上的差異
- 超過終端寬度的提示會折行並縮排；計畫內容每行縮排 4 格。
- stdout、stderr 都不是終端時不折行。

## 不在本 PR
`/resume`、`/copy` 選單、資料夾信任提示與助手文字的過濾由 D-181 處理。

## 測試
- 新增 pty 測試 `d180_prompt_spoof.rs`（12 項；其中 11 個攻擊案例在修正前全部失敗）與單元測試 7 項。
- 併入 main 後 `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 2617 項通過、0 失敗；`module_lint.py` 通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #675 1a685fdce91fa18dc8704fa0faa1e6026eee8055（pr_merge.py）
