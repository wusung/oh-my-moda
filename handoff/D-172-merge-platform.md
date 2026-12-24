**Task ID:** D-172
**PR:** #761 https://github.com/wusung/oh-my-moda/pull/761
**分支：** D-172-swe-20262374
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-172-swe-20262374
**Head：** 2ac18c1968d3ae272bdb8cf7fb0c0942f5748033
**標題：** D-172: 唯讀的 Bash 命令免詢問
**開立：** task_pr.py 2026-12-24 14:05:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-172（REQ-304 A 階段，不含 git）
**分支：** D-172-swe-20262374
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-172-swe-20262374

確定只讀取工作目錄的 Bash 命令（`ls`、`cat a.txt`、`grep -rn x .`、`ls | wc -l` 等）不再詢問，`-p` 也能執行。deny、ask 規則與 hook 仍優先。

## 本次修正（修正輪 2）

- **`printf 'abc%n' PATH && ls` 會執行目錄內假的 `ls`**：bash 的 `%n`、`[[ PATH=3 -eq 0 ]]`、`test -v 'a[PATH=3]'`、`"$[PATH=3]"` 都能改寫 PATH。唯讀判定與 allow 規則改為共用 `permission/readonly/builtins.rs`，只接受已證明沒有副作用的寫法。
- **看不懂的 `Read(…)` 規則搭配 `cat *.txt` 不詢問**：無效規則在載入設定時就被剔除，判定看不到。現在剔除時留下標記，萬用字元與遞迴讀取都改為詢問。
- **CI 的 `d180_prompt_spoof` 失敗**：命令含控制、雙向或零寬字元時一律詢問，字元定義與 D-180 共用。d180、d181 的測試沒有改動。

## 行為變動

與 allow 規則放行的命令寫在一起時，`[[ 1 -eq 1 ]]`、`[[ a =~ b ]]`、`[ -f *.txt ]`、`pwd -P` 現在要有規則才放行。D-219 既有測試全部通過，沒有修改。

## 驗證

- 合併 main 後 270 個測試檔、4,156 項：4,146 通過、0 失敗、10 忽略；doc 測試通過。
- 端到端：`sh` 為 dash 與 bash 時，PATH 被改寫後假的 `ls` 都不會執行。
- 隨機測試在同一個 shell 核對 PATH、HOME、PWD、IFS；模擬舊寫法時抓得到 `%n`。
- 只留 PATH、HOME、CI 的環境：d180、d181 與新的端到端測試都通過。

驗收條件與詳細結果：handoff/D-172-swe-20262379.md 的「修正輪 2」。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
