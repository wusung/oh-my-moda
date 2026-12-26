**Task ID:** D-225
**PR:** #736 https://github.com/wusung/oh-my-moda/pull/736
**分支：** D-225-swe-20262343
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-225-swe-20262343
**Head：** 4a2cc4cc6c0d48611cf0e92156e85b7d7fcbf227
**標題：** D-225: Bash 工具改用 bash 執行，權限判定採相同解讀
**開立：** task_pr.py 2026-12-26 16:17:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Bash 工具改用 bash 執行，權限判定同時改為 bash 的解讀（REQ-320 第一批，FR-320-01～10）。兩者放在同一個 PR，只改一邊會漏擋或誤擋。

- Task ID：D-225
- 分支：`D-225-swe-20262343`

## 退回標準（PM，2026-12-24；供審查引用）

1. 一般寫法漏擋，或 Claude Code 會擋而 ommd 漏擋 → 必修。
2. 刻意構造、且 Claude Code 同樣漏擋 → 已知限制，不退回，也不必為此多詢問。
3. allow 誤放行一律必修。

## 本次修正（修正輪 6）

1. **合併 main 的 D-220、D-194，接回 bash 讀法。** 兩邊的判定都保留：D-220 的實際執行命令比對、`find`／`xargs` 路徑，以及本分支的之後才執行的文字、索引讀法。
2. **第 6 次退回的兩例都改為視為看不懂**，不列為已知限制：
   - 啟用 `extglob` 後的 `@( #)`：括號內的 `#`、換行、`;` 不是註解與分隔。
   - here-doc 中以反斜線接續的分隔字（`EO\⏎F`）。相反的 `x\⏎EOF`（bash 不在這裡結束）也一併處理。
3. **隨機測試擴充**（`tests/characters.rs`）：加入 extglob 片段與兩個字元以上的 here-doc 分隔字；修正前 1,000 個命令內就重現第 6 次退回的 extglob 例。
4. **放行方向的隨機測試**：同一批命令中，判定放行、實際卻執行了沒有規則的程式，一律失敗。
5. **#844 review 的兩個備註**：`find -O3 ~`、`-D tree`、`--` 等全域選項不再讓起點被當成目前目錄；`{}` 的內容先扣預算才建立。
6. **判定成本**：合併後巢狀 `sh -c` 每一層都重新搜尋，改為最外層看一次；確定重複的解析才略過，並以隨機文字驗證略過的部分是子集（`restrict/later/tests.rs`）。已確定從嚴時，剩餘的搜尋量降為四分之一。
7. **確認 bash 時不安裝 `rm` 攔截程式**（合併 D-256 後才出現）：安裝時間原本算進 1 秒的時限，機器忙碌時會誤判沒有 bash 而改用 `sh`。選用時間的中位數由 487 ms 降到 33 ms；`checking_the_shell_does_not_install_the_rm_guard` 固定。
8. **測試式含任何展開都要詢問**（C23、FR-320-09）：D-172 的單元測試原本預期 `[[ $HOME != / ]]`、`test $((1+2)) -eq 3` 免規則，已改依 REQ-320。

## 審查重點

- `permission_rules/bash/restrict/later.rs`：`is_covered`、`is_closed` 決定哪些解析可以略過；`script` 超過總量時以 `not_searched` 留給內層看。
- `permission/protected/later.rs` 的 `visit_from`：內嵌腳本與最外層共用同一套走訪。
- `bash_script.rs` 的 `has_extended_patterns` 與 `heredoc_bodies`。
- 已知會多擋（與之前相同）：`git commit -m "rm x"; eval "$y"` 在 deny `Bash(rm *)` 時會擋下；`a[1;touch x;b]` 不會執行 `touch`，deny `Bash(touch *)` 時仍會擋下。

## 原有改動

- **選用 shell**：`oh-my-moda-config/src/shell.rs`。執行、判定、工具說明與 `ommd doctor` 都讀 `shell::current()`。找不到 bash 時退回 `sh`，兩種解讀都算。
- **環境清理**：移除金鑰與 `BASH_ENV` 等六個變數，沙箱內外相同。
- **會再計算的文字**：索引、算式、`declare -i/-n`、`${x@P}`、`PS4`、`trap`、`mapfile -C` 等位置的命令替換，單引號內也比對。
- hook、`statusLine`、外掛安裝命令維持 `sh`。

## 測試

- **隨機字元測試**：標準答案是真正的 bash、`bash --posix`、dash。修正輪 6 共跑 47 萬個命令（其中 7.2 萬個在最後一次修改判定之後），漏擋 0、誤放行 0（只執行判定沒有擋下或判定放行的命令，漏擋與誤放行只可能在其中）。
- **workspace 完整測試**（head 4a2cc4cc6，338 個執行檔，三個並行）：4928 項通過。並行時失敗的 2 項單獨重跑通過：`d297_resume_name::resume_name_match_is_exact`、`many_scripts_are_judged_quickly`（單獨執行約 0.2 秒，與不含本分支的版本相同）。
- **已知不穩定：`d252_resize::while_asking`。** 負載約 105 時各跑 40 次，不含本分支的版本失敗 2 次，本分支失敗 5 次；修正第 7 點之前是 25 次失敗 20 次。
- 判定時間（固定在效能核心、取三輪最小值）：最慢 287 ms，上限 1 秒。

## 已知限制（退回標準 2，附 Claude Code 2.1.358 實測）

以 `deny: ["Bash(touch *)"]`、允許 Bash 執行，隨機測試排除這一類：

| 命令 | Claude Code | ommd |
|---|---|---|
| `${X:-touch} PWN` | 沒有擋，建立了檔案 | 不擋 |
| `<()touch PWN` | 規則沒有擋；它以 zsh 執行，所以找不到命令 | 不擋 |

執行時才組出的文字（例如 `x=$(printf '\044(cmd)')`）、從其他檔案或環境變數讀入再執行的內容無法靜態判定；deny 擋不下，allow 不放行。

**未做**：AC-304-19 中選用 bash 的部分（沒有任何規則時 `[[ -f a.txt && 1 -lt 2 ]] && ls` 免詢問）。目前一律詢問，不會誤放行；需要在唯讀判定另加放行路徑，建議另立任務。

驗收條件：AC-320-01～14、17。AC-320-07 中尚未實作的位置（技能內嵌命令、`!` 模式、Monitor、背景執行）由各自的任務補測。
