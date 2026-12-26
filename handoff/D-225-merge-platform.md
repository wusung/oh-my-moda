**Task ID:** D-225
**PR:** #736 https://github.com/wusung/oh-my-moda/pull/736
**分支：** D-225-swe-20262343
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-225-swe-20262343
**Head：** dc9e0c06400f6f050bc75554d18802dbcfe9390d
**標題：** D-225: Bash 工具改用 bash 執行，權限判定採相同解讀
**開立：** task_pr.py 2026-12-26 18:16:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Bash 工具改用 bash 執行，權限判定同時改為 bash 的解讀（REQ-320 第一批，FR-320-01～10）。兩者放在同一個 PR，只改一邊會漏擋或誤擋。

- Task ID：D-225
- 分支：`D-225-swe-20262343`

## 退回標準（PM，2026-12-24；供審查引用）

1. 一般寫法漏擋，或 Claude Code 會擋而 ommd 漏擋 → 必修。
2. 刻意構造、且 Claude Code 同樣漏擋 → 已知限制，不退回，也不必為此多詢問。
3. allow 誤放行一律必修。

## 本次修正（修正輪 7）

第 7 次退回：`${HOME:$'a[\x24(cmd)]'}` 會執行 `cmd`，判定只看原文。

- **修正**：`bash_script/word.rs` 的 `math()` 另外把每一段 `$'…'` 換成實際字元再找一次（`ansi::decoded`）；`${…}`、`$[…]`、`$((…))`、`((…))`、雙引號與 here-doc 內都經過這裡。
- **範圍以列舉決定**：5 種外層 × 4 種變數 × 20 種運算子 × 4 種內容，另加有無前置指定，交給 bash 5.3.9 執行，549 個會執行 `mm`；修正後 deny 漏擋 0。退回理由之外，`"${Y:-$'\x24(cmd)'}"` 也屬同一類。
- **測試**：`reevaluated.rs` 的 `DIRECT` 新增 19 列、`inline_shells.rs` 的 `commands_in_encoded_arithmetic`（`.git` 寫入、`rm -rf ~`、`rm -rf /`）、端對端 `REVIEW_FAILS` 新增 5 列；隨機測試加入編碼後的命令。單元與隨機測試在修正前失敗、修正後通過。
- `docs/usage.md` 改正：`[[ … ]]` 單獨執行時目前仍會詢問。

## 修正輪 6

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
- **修正輪 7 的隨機測試**：10.8 萬個命令，漏擋 0、誤放行 0。
- **workspace 完整測試**（head dc9e0c064，339 個執行檔，三個並行）：4933 項通過。並行時失敗的 2 項單獨重跑通過。
- **既有的不穩定測試，與本分支無關**：忙碌時各跑 14 次，`d149_prompt_typeahead` 與 `sa355_approval_menu` 在不含本分支的版本（D-289 worktree）失敗 6、4 次，本分支 5、7 次。`d252_resize` 也有零星失敗；`while_asking` 在修正輪 6 比較時為 2/40 對 5/40。
- 判定時間（修正輪 6 量測，固定在效能核心、取三輪最小值）：最慢 287 ms，上限 1 秒。

## 已知限制（退回標準 2，附 Claude Code 2.1.358 實測）

以 `deny: ["Bash(touch *)"]`、允許 Bash 執行，隨機測試排除這一類：

| 命令 | Claude Code | ommd |
|---|---|---|
| `${X:-touch} PWN` | 沒有擋，建立了檔案 | 不擋 |
| `<()touch PWN` | 規則沒有擋；它以 zsh 執行，所以找不到命令 | 不擋 |

執行時才組出的文字（例如 `x=$(printf '\044(cmd)')`）、從其他檔案或環境變數讀入再執行的內容無法靜態判定；deny 擋不下，allow 不放行。

**未做**：AC-304-19 中選用 bash 的部分（沒有任何規則時 `[[ -f a.txt && 1 -lt 2 ]] && ls` 免詢問）。目前一律詢問，不會誤放行；需要在唯讀判定另加放行路徑，建議另立任務。

驗收條件：AC-320-01～14、17。AC-320-07 中尚未實作的位置（技能內嵌命令、`!` 模式、Monitor、背景執行）由各自的任務補測。
