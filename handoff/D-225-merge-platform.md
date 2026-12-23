**Task ID:** D-225
**PR:** #736 https://github.com/wusung/oh-my-moda/pull/736
**分支：** D-225-swe-20262343
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-225-swe-20262343
**Head：** 39c3f0472ec912ed8ef73c7bbc990e11ac2226f4
**標題：** D-225: Bash 工具改用 bash 執行，權限判定採相同解讀
**開立：** task_pr.py 2026-12-23 22:43:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Bash 工具改用 bash 執行，權限判定同時改為 bash 的解讀（REQ-320 第一批，FR-320-01～10）。兩者放在同一個 PR，只改一邊會漏擋或誤擋。

## 改動
- **選用 shell**：`oh-my-moda-config/src/shell.rs`。執行、判定、工具說明與 `ommd doctor` 都讀 `shell::current()`，會話內不變。找不到 bash 時退回 `sh`，警告一次。
- **環境清理**：寫在建立命令的共用函式，沙箱內外相同。移除金鑰與 `BASH_ENV` 等六個變數。
- **判定**：依 bash 文法解析 `[[ … ]]`；`${ 命令; }`、`${| 命令; }` 與算式中的命令也比對 deny、ask。退回 `sh` 時維持兩種解讀都算。
- hook、`statusLine`、外掛安裝命令維持 `sh`。

## 審查重點
- 差異測試 `permission_rules/bash/tests/differential.rs`：同一個命令交給判定函式與真正的 shell，比對實際執行的程式。以 11,800 個命令跑過，0 個不一致；開發中曾找到 14 個漏擋，都已修正。
- `d219_bash_rules.rs` 有兩個命令移出 deny 清單：只有 dash 會執行其中的 `touch`。另有測試確認 bash 下檔案沒有建立。

## 測試
- 合併 main 後，整個 workspace 的測試分批跑完並通過，含 bwrap 沙箱測試；`MODULE-LINT OK 892`。
- 每個命令的時間（release，100 次的中位數，兩次）：22.2 → 28.4 ms、25.6 → 23.0 ms，上限為增加 20 ms。

## 尚未涵蓋
- AC-320-11 前半（deny 下的 `sh -c '…'`）由 D-220 補端對端測試。
- AC-320-07 中尚未實作的位置（技能內嵌命令、`!` 模式、Monitor、背景執行）由各自的任務補測。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
