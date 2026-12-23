**Task ID:** D-225
**PR:** #736 https://github.com/wusung/oh-my-moda/pull/736
**分支：** D-225-swe-20262343
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-225-swe-20262343
**Head：** 7a1af2533a8492ad7f922c02803fc5176219d034
**標題：** D-225: Bash 工具改用 bash 執行，權限判定採相同解讀
**開立：** task_pr.py 2026-12-24 05:38:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Bash 工具改用 bash 執行，權限判定同時改為 bash 的解讀（REQ-320 第一批，FR-320-01～10）。兩者放在同一個 PR，只改一邊會漏擋或誤擋。

- Task ID：D-225
- 分支：`D-225-swe-20262343`
- worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-225-swe-20262343`

## 本次修正（審查退回 1677aa830）
審查指出 `$(…)` 內引號 here-doc 的反引號命令，存進變數後再計算時，deny、ask 會漏擋。以 bash 5.3 確認成立。

1. **不再逐一列出文字可能的位置**：命令中有計算點或執行點時，對整段原文從每一個 `$(`、`${ `、`${|`、反引號、`<(`、`>(` 各解析一次，不論在引號、here-doc、註解或另一個替換內（`bash_script/scan.rs`）。
2. **會把文字當成命令執行的位置**：`eval`、`bash -c`、`bash <<E`、`… | bash`、`source <(…)` 原本也漏擋，現在比對其中的命令。
3. **受保護路徑、危險刪除、`Read`／`Edit` 規則**：原本沒有檢查這些文字，`x='a[$(rm -rf /)]'; ((x))` 沒有被擋；現在共用 `protected::later::visit`。
4. **大括號**：`{touch,{1..2}}` 的命令名稱無法得知時改為詢問；`echo {1..300}` 不變。

## 審查重點
- `restrict/later.rs` 的 `search_later`：找到的命令可能含有新的計算點，會重複到沒有新內容為止；解析總量有上限，超過視為看不懂。
- `evaluated.rs` 的 `code`：哪些命令會執行文字。
- `protected/later.rs`：之後才執行的命令，以命令中曾經所在的每個目錄判定。
- 已知會多擋：
  - `git commit -m "rm x"; eval "$y"` 在 deny `Bash(rm *)` 時會擋下。
  - `a[1;touch x;b]` 不會執行 `touch`，deny `Bash(touch *)` 時仍會擋下。

## 原有改動
- **選用 shell**：`oh-my-moda-config/src/shell.rs`。執行、判定、工具說明與 `ommd doctor` 都讀 `shell::current()`。找不到 bash 時退回 `sh`，兩種解讀都算。
- **環境清理**：移除金鑰與 `BASH_ENV` 等六個變數，沙箱內外相同。
- **會再計算的文字**：索引、算式、`declare -i/-n`、`${x@P}`、`PS4`、`trap`、`mapfile -C` 等位置的命令替換，單引號內也比對（`permission_rules/bash/evaluated.rs`）。
- hook、`statusLine`、外掛安裝命令維持 `sh`。
- `d219_bash_rules.rs` 有兩個命令移出 deny 清單：只有 dash 會執行其中的 `touch`，另有測試確認 bash 下檔案沒有建立。

## 測試
- 差異測試（同一個命令交給判定函式與真正的 shell）：新的產生規則在修正前的 1,300 個命令中找到 331 個不一致；修正後 4 倍量，新規則 5,200 個、既有規則 17,800 個都是 0。
- 一般命令 32,365 個（取自 repo 的腳本、文件與測試）比對修正前後：改變 8 個，都是大括號命令名稱、`bash -c` 內層命中，或 `trap` 內的 `rm`；allow 沒有改變。
- 合併 main 後 `cargo check --workspace --tests` 通過；257 個測試目標中 256 個通過，另一個是 `oh-my-moda-ui` 依賴計時的終端測試，在高負載下失敗，單獨重跑通過；`MODULE-LINT OK 922`。
- 判定時間（release）：一般短命令 0.009 ms；1 萬字元的成對反引號或 `$(…)` 10～27 ms；最慢的是 1 萬字元全為 `$(`，受保護路徑判定 0.9 秒。

## 尚未涵蓋
- `$x touch f` 在 `x` 未設定時會執行 `touch`，deny 不解析變數；由 D-220 處理。
- 執行時才組出的文字（例如 `x=$(printf '\044(cmd)')`）無法靜態判定，deny 擋不下；allow 不放行。
- `sh -c`（含 AC-320-11 前半）、`find -exec`、`hash -p` 由 D-220 處理。
- 從其他檔案或環境變數讀入再執行的內容無法判定。
- AC-320-07 中尚未實作的位置（技能內嵌命令、`!` 模式、Monitor、背景執行）由各自的任務補測。

## Commits
```
7a1af2533 D-225: 補 Read、Edit 規則對之後才執行的命令的測試
976cff1c5 Merge branch 'main' into D-225-swe-20262343
540f41422 D-225: 不看位置掃描之後才計算或執行的文字，受保護路徑一併檢查
7e156877a Merge branch 'main' into D-225-swe-20262343
1677aa830 D-225: 陣列索引的各種讀法都比對，命令開頭依 bash 的規則判斷
489e95731 D-225: deny、ask 比對會再計算一次的文字，命令開頭的陣列索引視為一個字詞
cadfbdebb Merge branch 'main' into D-225-swe-20262343
39c3f0472 D-225: 差異測試增加樣本，讓放行數達到門檻
d3b849ad6 D-225: 合併 main
ee7a767b8 D-225: Bash 工具改用 bash 執行，權限判定採相同解讀
```

驗收條件：AC-320-01～14、17。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
