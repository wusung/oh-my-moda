**Task ID:** D-272
**PR:** #1016 https://github.com/wusung/oh-my-moda/pull/1016
**分支：** D-272-swe-20262664
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-272-swe-20262664
**Head：** c4c5dd532922163a2ad151f00d891840f64a37d4
**標題：** macOS 使用另一份唯讀命令清單，沒有核對過的一律詢問
**開立：** task_pr.py 2026-12-30 06:53:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（D-272）

唯讀 Bash 命令免詢問的清單是依 GNU 手冊核對的，macOS 內建程式的選項不同，可能誤放行。例如 `ls -T`、`stat -f` 是否取值與 GNU 相反，路徑會被當成選項的值而沒有檢查。

現在 macOS 使用另一份清單：只有手冊中確定唯讀的短選項免詢問，沒有列入的命令與選項一律詢問。Linux 的判定不變。

## 行為變更（只影響 macOS，需列入 v0.12.0 changelog）

- `base64`、`diff`、`ps`、`md5sum` 等沒有列入的命令，以及 `--color` 等長選項，改為詢問。
- 檔案引數之後還有選項時詢問，例如 `head a.txt -n 5`。BSD 程式遇到第一個檔案就不再解析選項，`head a -n ../b` 會讀 `../b`。

## 做法

不採用「在 Linux 清單標記例外」，因為漏標就會誤放行。`Place::macos` 是平台參數，兩份清單在任何系統上都測試。

## 沒有做

沒有 macOS 環境，清單依手冊整理，尚未在實機核對。

## 測試（GitHub Actions）

- 單元測試：macOS 的常用命令、意義不同的選項、檔案之後的選項、未列入的命令（同樣的寫法在 Linux 仍免詢問）、設定系統時間、範圍外的路徑與寫入。
- 既有測試：config `readonly`、`d172`，cli `d172`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1016 732f8dcaa6619da9622e27d0ea1a300fe51e6eac（pr_merge.py）
