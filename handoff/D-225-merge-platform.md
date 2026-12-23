**Task ID:** D-225
**PR:** #736 https://github.com/wusung/oh-my-moda/pull/736
**分支：** D-225-swe-20262343
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-225-swe-20262343
**Head：** 489e957314c52b9fe3f587b65454b6d7785d8975
**標題：** D-225: Bash 工具改用 bash 執行，權限判定採相同解讀
**開立：** task_pr.py 2026-12-23 23:54:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Bash 工具改用 bash 執行，權限判定同時改為 bash 的解讀（REQ-320 第一批，FR-320-01～10）。兩者放在同一個 PR，只改一邊會漏擋或誤擋。

- Task ID：D-225
- 分支：`D-225-swe-20262343`
- worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-225-swe-20262343`

## 本次修正（審查退回 39c3f0472）
審查指出 `a['$(touch PWN)']=1` 這類陣列索引會繞過 deny、ask。逐項實測 bash 會再計算文字的位置後，修正三類漏擋：

1. **索引與算式**：直接指定、`+=`、複合指定 `a=(['…']=1)`。
2. **先存進變數、之後才計算**：`x='a[$(cmd)]'; ((x))`、`declare -i`、`declare -n`、`${x@P}`、`PS4`，以及 `trap`、`mapfile -C` 的引數。
3. **索引含空白或運算子**：`a[0 + 1]=1 touch x` 的 `touch` 原本被當成引數。bash 在命令開頭把 `名稱[…]` 讀成一個字詞，解析器改為相同；受保護路徑的判定也因此修正。

做法：命令中有會再計算的位置時，deny、ask 才比對所有字面文字中的命令替換；只是提到命令的文字不受影響。allow 不放行這類內建命令。

也補上 `rule_decision.rs` 缺少的空白。

## 審查重點
- `permission_rules/bash/evaluated.rs`：哪些寫法與內建命令會再計算。
- `bash_script/word.rs` 的 `index`：在 `case` 內與樣式 `a[1)` 分不清楚時視為看不懂，不略過後面的命令。
- 已知會多擋：`((i++)); echo '$(touch x)'` 在 deny `Bash(touch *)` 時會擋下。

## 原有改動
- **選用 shell**：`oh-my-moda-config/src/shell.rs`。執行、判定、工具說明與 `ommd doctor` 都讀 `shell::current()`。找不到 bash 時退回 `sh`，兩種解讀都算。
- **環境清理**：移除金鑰與 `BASH_ENV` 等六個變數，沙箱內外相同。
- hook、`statusLine`、外掛安裝命令維持 `sh`。
- `d219_bash_rules.rs` 有兩個命令移出 deny 清單：只有 dash 會執行其中的 `touch`，另有測試確認 bash 下檔案沒有建立。

## 測試
- 差異測試（同一個命令交給判定函式與真正的 shell）：新的產生規則在修正前的 2,950 個命令中找到 44 個不一致；修正後 2,950 個與 11,800 個都是 0。
- `cargo check --workspace --tests` 通過；整個 workspace 的測試分批跑完並通過，含 bwrap 沙箱測試；`MODULE-LINT OK 902`。
- 每個命令的時間是在本次修正前量的，沒有重量：22.2 → 28.4 ms、25.6 → 23.0 ms，上限為增加 20 ms。

## 尚未涵蓋
- 執行時才組出的文字（例如 `x=$(printf '\044(cmd)')`）無法靜態判定，deny 擋不下；allow 不放行。
- `source <(…)`、`hash -p` 改名執行，deny 沒有比對，已回報 lead 決定歸屬。
- AC-320-11 前半（deny 下的 `sh -c '…'`）與 `eval` 由 D-220 處理。
- AC-320-07 中尚未實作的位置（技能內嵌命令、`!` 模式、Monitor、背景執行）由各自的任務補測。

## Commits
```
489e95731 D-225: deny、ask 比對會再計算一次的文字，命令開頭的陣列索引視為一個字詞
cadfbdebb Merge branch 'main' into D-225-swe-20262343
39c3f0472 D-225: 差異測試增加樣本，讓放行數達到門檻
d3b849ad6 D-225: 合併 main
ee7a767b8 D-225: Bash 工具改用 bash 執行，權限判定採相同解讀
```

驗收條件：AC-320-01～14、17。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
