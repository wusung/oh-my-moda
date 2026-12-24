**Task ID:** D-225
**PR:** #736 https://github.com/wusung/oh-my-moda/pull/736
**分支：** D-225-swe-20262343
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-225-swe-20262343
**Head：** 9d73fcab7d09b4341fbf42b92bc872676011e982
**標題：** D-225: Bash 工具改用 bash 執行，權限判定採相同解讀
**開立：** task_pr.py 2026-12-24 08:59:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Bash 工具改用 bash 執行，權限判定同時改為 bash 的解讀（REQ-320 第一批，FR-320-01～10）。兩者放在同一個 PR，只改一邊會漏擋或誤擋。

- Task ID：D-225
- 分支：`D-225-swe-20262343`
- worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-225-swe-20262343`

## 本次修正（審查退回 7a1af2533）
審查指出雙引號內 `${名稱:-…}` 的單引號讓解析器與 bash 的字詞結尾不同，後面的命令被當成文字。以 bash、`bash --posix`、dash 確認成立。

1. **分不清楚結尾就視為看不懂**：雙引號或 here-doc 內 `${…'…'…}` 的單引號之間若有引號、`$`、反引號、`{`、`}`，不再選一種讀法，deny、ask 會詢問，allow 不放行。`"${X:-it's}"`、`"${X//$'\n'/ }"` 等一般寫法不受影響。
2. **看不懂的命令仍指得出後面的命令**：從每一個分隔符號之後各解析一個命令（`bash_script/scan.rs` 的 `first_commands`），deny、受保護路徑與危險刪除都用。以前解析失敗時不檢查受保護路徑的寫入。
3. **以字元為單位的隨機測試**（`tests/characters.rs`）：標準答案只有真正的 shell。另外找到並修正：`$[…]` 與 `$((…))` 內未結尾的 `${`、`$((…)<<'E')` 其實是命令替換、`${` 內的 `<(…}`、POSIX 模式的 `"${…$'…"`、dash 把 `${X:'` 的引號當成運算子、dash 沒有 `${ 命令; }`。
4. **`$'…'` 寫成的名稱與路徑**：`$'rm' -rf /`、`> $'.git/x'` 改用 bash 後會真的執行，受保護路徑與危險刪除原本看不到。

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
- 隨機字元測試：在修正前的程式上，1,500 個命令內就找到本次退回的缺陷。修正後 8 組種子共 480,000 個命令，漏擋 0；bash、`bash --posix`、dash 各三分之一。這一輪只執行判定沒有擋下的命令，因為漏擋只可能在其中；另外 36,000 個全部執行，漏擋也是 0。
- 一般命令 32,365 個比對修正前後：選用 bash 時 deny、ask、allow 都沒有改變；退回 `sh` 時多 1 個詢問（`${${V1}}`）；受保護路徑多 2 個，都是含 `> .git/…` 範例的整段 Markdown。
- `cargo check --workspace --tests` 通過。`cargo test --workspace --no-fail-fast`：276 個目標通過，`d184_file_change_prompt`、`d214_live_reply` 失敗，以預設暫存目錄重跑都通過（`d184` 是我指定的 `TMPDIR` 路徑太長，畫面折行）。`MODULE-LINT OK 937`。
- 判定時間（最佳化建置）：一般短命令 0.06 ms；1 萬字元最慢的是 5,000 個未成對反引號，0.27 秒。

## 尚未涵蓋
- `touch$x f`、`${X:-touch} f`、`touch<() f` 與下一項同類（名稱含展開），隨機測試排除這一類。
- `$x touch f` 在 `x` 未設定時會執行 `touch`，deny 不解析變數；由 D-220 處理。
- 執行時才組出的文字（例如 `x=$(printf '\044(cmd)')`）無法靜態判定，deny 擋不下；allow 不放行。
- `sh -c`（含 AC-320-11 前半）、`find -exec`、`hash -p` 由 D-220 處理。
- 從其他檔案或環境變數讀入再執行的內容無法判定。
- AC-320-07 中尚未實作的位置（技能內嵌命令、`!` 模式、Monitor、背景執行）由各自的任務補測。

## Commits
```
9d73fcab7 D-225: 分不清楚 ${…} 結尾的寫法視為看不懂，以真實 shell 做隨機字元測試
d6c4a1a77 Merge branch 'main' into D-225-swe-20262343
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
