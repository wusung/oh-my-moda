**Task ID:** D-225
**PR:** #736 https://github.com/wusung/oh-my-moda/pull/736
**分支：** D-225-swe-20262343
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-225-swe-20262343
**Head：** 1677aa83095bb6b623b4852c81dfa27497113edf
**標題：** D-225: Bash 工具改用 bash 執行，權限判定採相同解讀
**開立：** task_pr.py 2026-12-24 00:41:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Bash 工具改用 bash 執行，權限判定同時改為 bash 的解讀（REQ-320 第一批，FR-320-01～10）。兩者放在同一個 PR，只改一邊會漏擋或誤擋。

- Task ID：D-225
- 分支：`D-225-swe-20262343`
- worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-225-swe-20262343`

## 本次修正（審查退回 489e95731）
審查指出 `-p a[1;touch PWN;b]`、`A=1 ! a[1;touch PWN;b]` 的 `touch` 會執行，解析器卻把它當成索引略過。lead 以 bash 5.3 確認成立（單獨的 `-p`、`--` 開頭是 bash 自己的選項錯誤，前面有 `true;` 時會執行）。

1. **不再只靠一種讀法**：索引有不同讀法時，`bash_script::readings` 產生三種：依 bash 的規則、一律切開、一律視為一個字詞。deny、ask 任一種符合就生效；allow 全部符合才放行。只加「切開」不夠：`a[ # ]; cmd` 切開後 `cmd` 會變成註解。
2. **修正條件本身**：新檔 `bash_script/leading.rs` 依前一個字詞的種類判斷，與 bash 5.3.9 的「前綴 × 前綴」實測結果相符。
3. **補上遺漏的呼叫端**：
   - `excludedCommands` 原本只用一種讀法；現在有不同讀法的命令留在沙箱。
   - 會再計算的文字（算式、`trap` 等）內層也比對三種讀法。
   - 退回 `sh` 時，含索引的命令原本沒有加入 dash 的解讀，也會漏擋。

## 審查重點
- `bash_script/leading.rs`：`Lead` 的狀態轉換，以及 `has_index` 何時產生其他讀法（只會多算）。
- `reading.rs` 的 `readings`、`bash_script.rs` 的 `in_every_reading`。
- 已知會多擋：
  - `a[1;touch x;b]` 不會執行 `touch`，deny `Bash(touch *)` 時仍會擋下。
  - `((i++)); echo '$(touch x)'` 在 deny `Bash(touch *)` 時會擋下。

## 原有改動
- **選用 shell**：`oh-my-moda-config/src/shell.rs`。執行、判定、工具說明與 `ommd doctor` 都讀 `shell::current()`。找不到 bash 時退回 `sh`，兩種解讀都算。
- **環境清理**：移除金鑰與 `BASH_ENV` 等六個變數，沙箱內外相同。
- **會再計算的文字**：索引、算式、`declare -i/-n`、`${x@P}`、`PS4`、`trap`、`mapfile -C` 等位置的命令替換，單引號內也比對（`permission_rules/bash/evaluated.rs`）。
- hook、`statusLine`、外掛安裝命令維持 `sh`。
- `d219_bash_rules.rs` 有兩個命令移出 deny 清單：只有 dash 會執行其中的 `touch`，另有測試確認 bash 下檔案沒有建立。

## 測試
- 差異測試（同一個命令交給判定函式與真正的 shell）：新的產生規則在修正前的 900 個命令中找到 17 個不一致；修正後 4 倍量 6,000 個為 0，既有規則 4 倍量 12,800 個為 0。
- `cargo check --workspace --tests` 通過；`cargo test` 分成 CLI 與其餘兩部分跑完整個 workspace，3,804 個測試通過，含 bwrap 沙箱測試；`MODULE-LINT OK 903`。
- 判定時間（release）：沒有索引的命令不變；含索引的短命令 0.010 → 0.025 ms；1 萬字元、909 個索引 2.4 → 7.1 ms；巢狀 39 層最慢 159 ms，沒有隨層數成倍增加。

## 尚未涵蓋
- `$x touch f` 在 `x` 未設定時會執行 `touch`，deny 不解析變數（既有限制，usage 已寫明），已回報 lead。
- 執行時才組出的文字（例如 `x=$(printf '\044(cmd)')`）無法靜態判定，deny 擋不下；allow 不放行。
- `eval`、`sh -c`（含 AC-320-11 前半）、`source <(…)`、`hash -p` 由 D-220 處理。
- AC-320-07 中尚未實作的位置（技能內嵌命令、`!` 模式、Monitor、背景執行）由各自的任務補測。

## Commits
```
1677aa830 D-225: 陣列索引的各種讀法都比對，命令開頭依 bash 的規則判斷
489e95731 D-225: deny、ask 比對會再計算一次的文字，命令開頭的陣列索引視為一個字詞
cadfbdebb Merge branch 'main' into D-225-swe-20262343
39c3f0472 D-225: 差異測試增加樣本，讓放行數達到門檻
d3b849ad6 D-225: 合併 main
ee7a767b8 D-225: Bash 工具改用 bash 執行，權限判定採相同解讀
```

驗收條件：AC-320-01～14、17。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
