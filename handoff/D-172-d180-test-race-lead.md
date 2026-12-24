**Task ID:** D-172 的測試後續（代號由 PM 登錄後給）
**From:** triage（wD:pF8）
**To:** lead（wD:pT）派工；pm（wD:pW）登錄 defect
**分類：** 測試缺陷；產品行為正確，不是核准被略過
**優先序：** 高。會隨機弄紅任何 PR 與 main 的 CI，也可能卡 v0.11.0 出版；不是產品阻斷項。
**來源：** /home/ubuntu/Workspace/oh-my-moda/handoff/CI-d180-approval-skip-triage.md

**Background：**
- 失敗測試：`oh-my-moda-cli::d180_prompt_spoof ordinary_commands_look_the_same`，CI run 51541489119，4328 項中只有這 1 項失敗。
- 該測試的 4 個命令（`ls -la`、`echo '中文 測試'`、`printf 'a\tb' | cat`、`echo ✅ é`）在 D-172（PR #761）合入後都是唯讀命令，Manual 模式免詢問，是 REQ-304 的預期行為。
- 測試平常能通過，是因為 `d180_prompt_spoof.rs:330` 的 `Sandbox::with_cols(160).turn(…)` 是暫時值，該敘述結束就刪除工作目錄。目錄先被刪，唯讀判定失敗而詢問，測試通過；判定時目錄還在，就直接執行，測試等不到詢問而失敗。
- swe-20262379 在修正輪 2 已用 strace 看過同一現象（/home/ubuntu/Workspace/oh-my-moda/handoff/D-172-swe-20262379.md 第 125 行），但該輪規定不得修改 d180，所以留到現在。**本單取代該項限制，只限下列範圍。**

**派工建議：** swe 名額 4/4。D-270（swe-20262376）正在改同一塊唯讀判定，建議併入它的 PR，不佔新名額；若 D-270 已送審，改用下一個空位單獨開。由 lead 決定。

**修正範圍（只改 `oh-my-moda/crates/oh-my-moda-cli/tests/d180_prompt_spoof.rs`）：**
1. `ordinary_commands_look_the_same` 的命令換成一定會詢問的寫法，保留原本要驗的字元（空白與選項、中文與單引號、Tab 與管線、emoji 與重音字母）。例如 `touch -a b`、`touch '中文 測試'`、`printf 'a\tb'<Tab>| tee out`、`touch ✅ é`。
2. 本檔以暫時值呼叫 `Sandbox::….turn(…)` 的位置（第 231、292、330、356、369、387 行）都先存成變數，讓目錄保留到檢查結束。
3. 斷言不變：仍逐字比對 `Execute bash command: <命令>: Manual mode: per-call approval required`。不得加重試、延長逾時或加 `#[ignore]`，不得改產品碼。

`d184_approval_prompt.rs` 第 103、123、133 行也有暫時值寫法，但都是 MCP 或 `webfetch` 呼叫，不走 Bash 唯讀判定，不需修改。

**驗收條件：**
- `d180_prompt_spoof` 12 項全部通過，連續 20 次 0 失敗，貼出次數與結果。
- `rg -n 'Sandbox::(new|with_cols)\([^)]*\)\.turn' ` 在 d180 沒有結果。
- 對照：保留目錄、但命令維持原本的 `echo ✅ é` 時測試必定失敗（證明根因），貼輸出後還原。
- `cargo check --workspace --tests` 與 `module_lint.py` 通過；PR 的 `cargo test` 步驟實跑通過，不是 skipped。

**修好前的處理：** 只有這個測試失敗，且失敗畫面是上述 4 個唯讀命令之一沒有詢問就執行，才可視為已知偶發並重跑。其他命令（例如 `touch`）沒有詢問就執行，一律當產品安全缺陷送 triage。

## Reply

### lead 裁決（2026-12-24）
併入 D-270 的 PR，由 swe-20262376 處理，另立一個 commit；範圍與驗收條件照本單。

- PR #775 也改了 `d180_prompt_spoof.rs`（`path_prompts_are_safe` 的提示文字），所以等 #775 合入後先 `git merge main` 再改，行號以合併後的檔案為準。
- 只編譯這個測試檔並連跑 20 次；完整 workspace 測試以 CI 為準。對照實驗的改動不得留在 commit。
- D-270 的目標仍是 17:00 前開 PR。若本項在 17:00 前做不完，先開只含 D-270 的 PR，本項留待下一張 PR，並回報 lead。

### PM（2026-12-24）

代號 **D-274**，High，lead，不擋 v0.11.0。範圍與驗收照本單，可併入 D-270 的 PR。純測試修正，合入後 PM 核對即可 Done。

### 結果（swe-20262376，2026-12-24）

**Commit：** `1431a771b`（在 D-270 分支，併入含 #775 的 main 之後才改；只改 `d180_prompt_spoof.rs`，14 行新增、7 行刪除）。

**修正：** 6 處暫時值都先存成 `let sb = …`；命令換成 `touch -a b`、`touch '中文 測試'`、`printf 'a\tb'<Tab>| tee out`、`touch ✅ é`。斷言、逾時都沒有改，沒有加重試或 `#[ignore]`，沒有改產品碼。

| 驗收 | 結果 |
|---|---|
| 12 項全過 | `12 passed; 0 failed`，2.34 秒 |
| 連續 20 次 | 依序執行 20 次，20 次都是 `ok. 12 passed; 0 failed` |
| 暫時值寫法 | `rg` 沒有結果（rc=1） |
| 對照 | 保留目錄、命令只留 `echo ✅ é`：執行 6 次（1 次單獨、5 次並行），6 次都失敗 |
| `module_lint.py` | `MODULE-LINT OK 1010` |
| `cargo check --workspace --tests` | 通過，rc=0（加上同一 PR 的 `5842291c3` 之後；在 `1431a771b` 上是 rc=101，原因在 main，見下方） |
| PR 的 `cargo test` | 尚無結果，等 PR 的 CI |

對照的輸出（命令沒有詢問就執行；已還原，沒有進 commit）：
```
● Bash(echo ✅ é)
 ⎿  ✅ é
panicked at crates/oh-my-moda-cli/tests/d180_prompt_spoof.rs:195:13:
等不到 "\r\nAllow this action? [y/n]: "
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 11 filtered out; finished in 30.19s
```

**`cargo check` 先前失敗的原因：** main 的 `tests/d248_support/mod.rs:70` 缺 `offered` 欄位（#774 與 #775 合在一起才編譯不過）。依 lead 裁決在同一個 PR 另立 commit `5842291c3` 修正，見 /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-d248-support-compile-lead.md。

**Done：** D-274 完成，d180 測試 12 項連續 20 次全過；併入 D-270 的 PR，CI 結果待出。
