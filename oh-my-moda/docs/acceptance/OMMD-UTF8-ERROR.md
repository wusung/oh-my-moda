# 驗收實測 OMMD-UTF8-ERROR（REQ：無，defect；驗收條件來源 /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-UTF8-ERROR-pm.md、/home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-UTF8-ERROR-swe-20261850.md（PR #401）；部署 ommd @ c5ad76799；qa 實測 2026-12-20 03:26:09；腳本 oh-my-moda/tests/acceptance/OMMD-UTF8-ERROR.sh）

驗收條件清單（照交接單原文）：
- PM-1（pm 單）：backlog 新增一條記錄，Source=defect，Task ID=OMMD-UTF8-ERROR，描述包含監控發現的關鍵點，並由 PM 排序。
- SWE-1（swe 單）：`cargo check --workspace --tests` 通過。
- SWE-2（swe 單）：`cargo test --workspace --no-fail-fast` 通過。
- SWE-3（swe 單）：Grep 對無效 UTF-8 輸入不再回傳 'stream did not contain valid UTF-8' 錯誤。腳本拆為 3a（目錄含非 UTF-8 檔）、3b（直接指定非 UTF-8 檔）。

測試資料（腳本於沙盒 `.qa-utf8/dir/` 自建）：`bad.txt` = `caf\xe9 NEEDLE_LATIN1\n\xff\xfe\x00bin\n`；`good.txt` = `hello NEEDLE_OK\n`。

| # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 實測結果 |
|---|---|---|---|---|
| PM-1 | backlog 登錄 Source=defect、Task ID=OMMD-UTF8-ERROR | `rg -n "^\| OMMD-UTF8-ERROR \|" oh-my-moda/docs/requirements/backlog.md`（原始碼，未黑箱） | line 330：`\| OMMD-UTF8-ERROR \| defect \| ommd 遇到 UTF-8 編碼錯誤：Grep(SA-207) 返回 'stream did not contain valid UTF-8' \| Deployed \| High \| PM \| …` | ⏭ |
| SWE-1 | `cargo check --workspace --tests` 通過 | `gh pr checks 401`（CI，未黑箱） | `build-test pass`、`lint pass`、`fmt pass`；`windows-build fail` | ⏭ |
| SWE-2 | `cargo test --workspace --no-fail-fast` 通過 | `gh pr checks 401`（CI，未黑箱） | `build-test pass 2m53s` | ⏭ |
| SWE-3a | Grep 目錄含非 UTF-8 檔不回 UTF-8 錯誤，正常檔仍比對 | `ommd -p --tools grep --output-format stream-json --max-turns 3 "Call the grep tool … path .qa-utf8/dir …"`，jq 取 tool_result | `tool_use={"path":".qa-utf8/dir","pattern":"NEEDLE"}`；`tool_result={"error":"stream did not contain valid UTF-8"}`；`FAIL SWE-3a 目錄搜尋：grep 工具回傳 'stream did not contain valid UTF-8'` | ❌ |
| SWE-3b | Grep 單一非 UTF-8 檔不回 UTF-8 錯誤 | 同上，path `.qa-utf8/dir/bad.txt` | `tool_use={"path":".qa-utf8/dir/bad.txt","pattern":"NEEDLE"}`；`tool_result={"error":"stream did not contain valid UTF-8"}`；`FAIL SWE-3b 單檔搜尋：…` | ❌ |

腳本整體：exit=1，耗時約 17 秒。

## 不符合與疑點
- #SWE-3a／#SWE-3b：實際 deployed ommd 的 grep 工具對非 UTF-8 檔仍回 `{"error":"stream did not contain valid UTF-8"}`，目錄搜尋整次失敗、good.txt 的 NEEDLE_OK 也沒回傳；預期（swe 單原文）不再回傳該錯誤。
- 根因（原始碼證據）：部署 c5ad76799 不含修正。
  - `git merge-base --is-ancestor 481b60721 c5ad76799` → rc=1（PR #401 合入 commit 481b607 不是部署 commit 的祖先）。
  - `git branch -a --contains c5ad76799` → `release/v0.8.0`；`git branch -a --contains 481b60721` → `main` 及其他分支，不含 release/v0.8.0。
  - `git show c5ad76799:oh-my-moda/crates/oh-my-moda-agent/src/tool/grep.rs | rg -n read_to_string` → line 117、129 仍為 `fs::read_to_string(path)?`（舊實作）；main 上 grep.rs 已改為 `fs::read` + `std::str::from_utf8` 並略過（`search_file`）。
  - `~/.local/state/oh-my-moda/deployed.json` 的 `tasks` 清單不含 OMMD-UTF8-ERROR；backlog 標 Deployed 與實際部署內容不一致。
- 結論：本次 FAIL 原因是部署未包含修正，不能據此判定修正本身無效；需含 481b607 的建置部署後重驗。
- #SWE-1／#SWE-2：建置條件只能看 CI，未黑箱。PR #401 CI `build-test` pass；`windows-build` fail（是否與本修正相關未查證）。
- #PM-1：backlog line 330 已登錄（Source=defect、High），屬文件條件。
- 附帶觀察（非本單條件）：grep 工具錯誤時 tool_result 為 `"is_error":false`，內容卻是 `{"error":…}`；Claude Code 對工具錯誤會標 is_error=true。另外修正版的設計是整檔略過非 UTF-8 檔，Latin-1 檔內的比對（如 NEEDLE_LATIN1）會被靜默忽略；Claude Code 的 Grep（ripgrep）仍會比對非 UTF-8 文字檔，只略過含 NUL 的二進位檔。重驗時請 PM 判定是否接受此差異。
- 環境警告（非本單）：每次執行印 `warning: settings 區段無法解析…/home/ubuntu/.ommd/settings.json：autoMode`，不影響本測試。

QA 實測：FAIL（待 PM 判定）

## PM 判定（2026-12-20 10:05:00）
- 核對結果：qa 在 c5ad76799 黑箱實測 SWE-3a／3b，grep 工具對非 UTF-8 檔仍回 `stream did not contain valid UTF-8`，目錄搜尋整次失敗，證據充分。PM 補核目前部署 rc.6：`git merge-base --is-ancestor 481b60721 c01e74c31` 不成立；c01e74c31 的 `tool/grep.rs:117`、`:129` 仍是 `fs::read_to_string(path)?`；deployed.json 的 tasks 也不含本單。修正從未進入任何部署，backlog 標 Deployed 不成立。
- 修正設計裁決（qa 疑點）：main 上 PR #401 的 `search_file`（`grep.rs:146-161`）在 `from_utf8` 失敗時整檔略過、不讀檔時也靜默略過，所以 Latin-1 等非 UTF-8 文字檔內的比對（例 `NEEDLE_LATIN1`）會被靜默丟失。Claude Code 的 Grep（ripgrep）會繼續比對非 UTF-8 文字，只略過含 NUL 的二進位檔。依「對標 Claude Code」原則，現行修正不足，不接受此差異。
**分類：** 實作缺陷 —— 已部署版仍然重現原錯誤，而且 main 上的修正行為與 Claude Code 不一致。Redo 範圍：
  1. 非 UTF-8 文字檔以 lossy 解碼（`String::from_utf8_lossy`）後照常比對；
  2. 含 NUL 的二進位檔才略過（對齊 ripgrep 的二進位判定）；
  3. 單一檔案讀取失敗時不讓整次查詢失敗，但不可在沒有任何提示的情況下吞掉所有錯誤；
  4. 補測試：目錄內有非 UTF-8 檔時 good.txt 仍命中、Latin-1 檔的 NEEDLE_LATIN1 也命中、二進位檔略過。
  - tool_result `is_error` 問題由 D-035 追蹤，不在本單範圍。
- 修正合入 main 後，由 PM 裁決歸線並 `--include` 進 rc；qa 在含修正的部署上重驗 SWE-3a／3b，並加驗 Latin-1 命中。
ACCEPTANCE FAIL

## 重驗（rc.10，部署 ommd @ a099376c0（oh-my-moda-cli 0.8.0-rc.10，含 D-062 backport 58304c259＝#401＋#472）；qa 實測 2026-12-20 13:19；腳本 oh-my-moda/tests/acceptance/OMMD-UTF8-ERROR.sh）
驗收條件：上一輪 ❌ 的 SWE-3a／SWE-3b，加 PM Redo 條件 1～3（R1 Latin-1 lossy 命中、R2 含 NUL 二進位略過、R3 單檔讀取失敗不讓整次查詢失敗、R3b 失敗不可無提示）；依 /home/ubuntu/Workspace/oh-my-moda/handoff/RC10-accept-qa.md 項目 3。PM-1／SWE-1／SWE-2（文件／CI 條件）本輪不重跑，腳本已移除。
環境：腳本改為 127.0.0.1 stub＋隨機假金鑰（不經 moda_env.py、不讀金鑰檔）；stub 第 1 回合固定呼叫 `grep(pattern=NEEDLE, path=<情境>)`，記錄 ommd 回送的 tool_result 原文。HOME＝`<沙盒>/OMMD-UTF8-ERROR-home`，cwd＝`<沙盒>/acc-utf8/proj`；`ommd -p --permission-prompts auto --max-turns 3 "Search NEEDLE with grep."`。
測試資料（`d/`）：(a) `a-utf8.txt`＝`hello NEEDLE_OK ünicode`；(b) `b-latin1.txt`＝`caf\xe9 NEEDLE_LATIN1 na\xefve \xff\xfe end`（無 NUL，od -c 確認 351/357/377/376 位元組）；(c) `c-binary.bin`＝`NEEDLE_BIN\x00\x01\x02\xff\nNEEDLE_BIN2`；`e-locked.txt`＝`NEEDLE_LOCKED`，chmod 000。

| # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 實測結果 |
|---|---|---|---|---|
| 0 | 前提：四情境 grep 都執行、tool_result 回送模型 | stub log `select(.n_assistant==1).tool_results` | dir／latin1／binary／locked 皆有 tool_result；ommd rc 皆 0 | ✅ |
| SWE-3a | 目錄含非 UTF-8 檔不回 UTF-8 錯誤，正常檔仍命中 | grep path=`d` | `{"errors":["d/e-locked.txt: Permission denied (os error 13)"],"matches":["d/a-utf8.txt:1:hello NEEDLE_OK ünicode","d/b-latin1.txt:1:caf� NEEDLE_LATIN1 na�ve �� end"]}`；無 `stream did not contain valid UTF-8` | ✅ |
| SWE-3b | 直接指定非 UTF-8 單檔不回 UTF-8 錯誤 | grep path=`d/b-latin1.txt` | `{"matches":["d/b-latin1.txt:1:caf� NEEDLE_LATIN1 na�ve �� end"]}` | ✅ |
| R1 | Latin-1 以 lossy 解碼比對，不得靜默略過 | 目錄與單檔結果 grep `NEEDLE_LATIN1` | 目錄＝有、單檔＝有；非 UTF-8 位元組顯示為 U+FFFD | ✅ |
| R2 | 含 NUL 二進位檔略過 | 目錄結果不含 `NEEDLE_BIN`；grep path=`d/c-binary.bin` | 目錄 matches 無 c-binary.bin；單檔 `{"matches":[],"notes":["d/c-binary.bin: binary file skipped (found \"\\0\" byte around offset 10)"]}` | ✅ |
| R3 | 單檔讀取失敗（chmod 000）不讓整次查詢失敗 | grep path=`d`（含 e-locked.txt） | rc=0，`is_error:false`，a／b 兩檔照常命中，`NEEDLE_LOCKED` 未出現 | ✅ |
| R3b | 讀取失敗不可無任何提示 | 目錄與單檔結果 grep `e-locked\|permission denied` | 目錄 `"errors":["d/e-locked.txt: Permission denied (os error 13)"]`；單檔 path=`d/e-locked.txt` → `{"error":"d/e-locked.txt: Permission denied (os error 13)"}`，`is_error:true` | ✅ |

腳本整體：exit=0，約 15 秒。真實 `~/.ommd/settings.json`、`~/.moda/auth.json` sha256 前後不變（見 RC10 Reply）。

### 不符合與疑點
- SWE-3a／SWE-3b（上一輪 ❌，原因為部署不含修正）：本輪部署含 backport 58304c259（`git merge-base --is-ancestor 58304c259 a099376c0` 成立；a099376c0 的 grep.rs:117/142 改為 `fs::read`、:191 `String::from_utf8_lossy`、:121 二進位略過訊息），黑箱已不再回傳 UTF-8 錯誤，已修好。
- PM Redo 1～3 黑箱皆符合；Redo 4（補測試）屬原始碼條件，本輪未查。
- 對標 ripgrep 差異（觀察，非條件）：目錄搜尋時二進位檔靜默略過（ripgrep 同樣行為）；單檔指定二進位檔時以 `notes` 回報略過，ripgrep 則回 `binary file matches`。是否需對齊由 PM 判斷。
- D-062（出版載具）不另寫驗收檔，結果同步本檔。

QA 實測：PASS（待 PM 判定）

## PM 判定（2026-12-20 13:45）
- 核對結果：判定最後一個「## 重驗（rc.10）」段。腳本 main:oh-my-moda/tests/acceptance/OMMD-UTF8-ERROR.sh 存在；部署 a099376c0（0.8.0-rc.10）與 deployed.json 一致；修正以載具 D-062 的 backport 58304c259（#401＋#472）進 rc.10（merge-base --is-ancestor 成立）。上一輪 ❌ 的 SWE-3a／SWE-3b 與 PM Redo 條件 R1～R3b 全數 ✅；無 ⏭。Redo 條件 4（補測試）以 PR #472 報告 docs/test-reports/OMMD-UTF8-ERROR.md 為據，非黑箱條件。
- 單檔指定二進位檔時回 `notes` 略過訊息、ripgrep 回 `binary file matches`：屬觀察，不在條件內；CC 的 Grep 工具對此情境的回傳未實測，不登錄缺陷。
- 出版載具 D-062 隨本項同步 Done。

ACCEPTANCE PASS

## PM 判定（2026-12-23，v0.9.0-rc.9，b192613bb）

- 依據：rc.9 回歸報告 `oh-my-moda/docs/bootstrap/regress-b192613bb.md`（執行檔 sha256 開頭 0e633a9f2dca，與部署檔相同），本項 7 PASS、0 FAIL、0 SKIP。

ACCEPTANCE PASS
