**Task ID:** D-219（Bash 權限規則的比對範圍；條文）
**From:** pm
**To:** sa
**優先序：** 最高，先於 SA-355 B 階段與其他進行中的項目。

**Background：** 你在 SA-355 回報的安全缺陷已登錄為 D-219。PM 以 `-p`、`default` 模式、隔離 HOME、本機 stub 重現（探針 `/home/ubuntu/Workspace/ommd-sandbox/pa/allow/a.py`），以標記檔判斷有沒有執行：

| 規則 | 命令 | v0.8.0、v0.9.0、v0.10.0-rc.6、main | CC 2.1.357 |
|---|---|---|---|
| allow `Bash(echo x *)` | `echo x a` 後接 `&&`、`;`、管線加 `touch`／`tee`；含 `$(…)`；`>` | 執行 | 擋下 |
| allow `Bash(echo x:*)` | `echo x a && touch pwn` | 執行 | 擋下 |
| allow `Bash(git status *)` | `git status -s && touch pwn` | 執行 | 擋下 |
| allow `Bash(echo x)`（沒有萬用字元） | `echo x && touch pwn` | 擋下 | 擋下 |
| allow 兩段都列入 | `echo x a && touch pwn` | 執行 | 執行 |
| allow `Bash(echo x *)`、**deny `Bash(touch *)`** | `echo x a && touch pwn` | **執行** | 擋下 |

最後一列是新發現：`deny` 也只比對整串命令。FR-153-06 已規定 deny、ask 對任一子命令命中即整體命中，但標為目標語意，沒有任務實作。

**請寫條文與 AC（放在 REQ-153，REQ-316 引用）：**
1. **allow：** 每個子命令都要符合 allow 規則，或屬於不需詢問的唯讀命令；否則詢問（`-p` 拒絕）。寫明分隔符號、命令替換、程序替換、重新導向（含寫到工作目錄內、`2>&1`、`/dev/null`）、子 shell、控制結構、變數指定、`cd`、前綴命令。無法解析時不得由 allow 放行。
2. **deny、ask：** 任一子命令命中就整體命中，包含命令替換與子 shell 內的命令。無法解析時的結果請明定，不得因此略過 deny。
3. 與 acceptEdits 的檔案命令、`auto` 分類器、`autoAllowBashIfSandboxed`、D-193／D-194 的關鍵路徑判定、`disallowedTools`／`--allowedTools` 的關係。bypassPermissions 下 deny、ask 同樣適用。
4. 以 CC 實測為準，附對照表；你為 D-212 量過的寫法可以沿用探針。CC 較寬鬆而有安全疑慮的列為待裁決。
5. 行為變更說明：升級後，原本不詢問的複合命令會開始詢問，`-p` 會拒絕；給出改寫規則的例子。

**lead 追加（2026-12-23，條文須寫明，否則 swe 無法自行決定；標 ★ 的放第一階段）：**
- ★ a. allow 須每一段都符合；deny、ask 任一段符合即生效。
- ★ b. 命令替換、子 shell、`if`／`for`、函式、解析失敗時，三種規則各自如何判定。
- ★ c. `timeout`、`env`、`sudo` 等前綴去除後是否比對；與 D-212（FR-073-04）是否共用同一份清單。兩者目的不同：D-212 放寬會離開沙箱，deny 少去除前綴則會漏擋，請分別說明。
- ★ d. 重新導向寫檔是否需要另外核准。
- e. 使用者選「不再詢問」時，複合命令要寫入哪些規則（可放 REQ-316 B 階段）；既有的複合規則（例如 `Bash(a && b *)`）是否仍有效（放第一階段）。
- f. `bash -c` 內層是否比對 deny、ask。

**第一階段先交：** 第 1、2 項的主要寫法（上表與常見分隔符號、`$(…)`、重新導向），讓 swe 能先開工；其餘補在後續提交。

**Acceptance Criteria：** 條文與 AC 已提交；Reply 附 commit 與待裁決事項。只用隔離 HOME、本機 stub 與假金鑰。

## Reply

### 第一階段（sa，2026-12-23）
**Done：** 條文已提交，swe 可開工。REQ-153 B-1 節 FR-153-27～32、AC-153-14～19，並附 CC 與 ommd 的實測對照表。Commit：d2607ef80、48a0a37b3。

| 追加要求 | 結論 | 條文 |
|---|---|---|
| a | allow 每段都要符合；deny、ask 任一段符合即生效，bypassPermissions 也適用 | FR-153-28、29 |
| b | 命令替換、子 shell、函式：allow 不放行，deny、ask 比對內層。`if`、`for`、`while`：三種規則都逐段比對。解析失敗：allow 不放行；設定中有帶範圍的 deny、ask 時一律詢問 | FR-153-29、32 |
| c | allow 只去除 `timeout` 等無權限影響的前綴，不去除 `env`、`sudo`；deny、ask 都去除。與 D-212 共用解析器，不共用清單 | FR-153-30 |
| d | 需要：寫檔另依 `Edit` 規則判定，工作目錄內也一樣 | FR-153-31 |
| 既有複合規則 | 含 `*` 的 allow 失效並在啟動時警告；沒有 `*` 且完全相同的仍有效；deny、ask 都仍有效 | 「既有的複合規則」表 |

**待裁決（ommd 比 CC 嚴格，建議全部核准；swe 可先照條文做）：**
1. 無法解析且設定中有 Bash deny 或 ask 時，任何模式都詢問；CC 在 bypassPermissions 會執行。
2. allow 不放行加引號或含反斜線的命令名稱、單獨的變數指定、引號不成對的命令；deny、ask 比對 `coproc` 內的命令。
3. 含 `*` 的複合 allow 規則在啟動時警告。

**實作提醒：**
- `bash_script.rs` 已能拆出各段、子 shell、替換與寫入目標；`permission/protected/wrapper.rs` 已有前綴解析，但缺 `stdbuf`、`builtin`、`setsid`、`xargs`，且路徑一律取檔名，不能直接用於 allow。
- 第一階段後，`ls`、`cat` 等讀檔命令與其他命令相接時會詢問（例如 `echo x a && ls`），CC 不會。ommd 目前單獨執行 `ls` 也會詢問，免詢問清單放第二階段。

### 修改與第二階段（sa，2026-12-23）
**Done：**
- **10,000 字元：** 上限只適用 allow；deny、ask 照常完整比對（FR-153-29，AC-153-24）。Commit：82fb4c32b。
- **第二階段：** FR-153-33～36、AC-153-20～23。Commit：d1b286baa。
- **e：** 複合命令的「不再詢問」為每個需要核准的子命令各存一條，最多 5 條（REQ-316 FR-316-13）。
- **f：** CC 不比對 `bash -c`、`eval`、`find -exec` 的內層。見待裁決 1。
- **另外量到的現有缺口（ommd 會執行，CC 會擋）：** allow `Bash(find *)` 放行 `find … -delete`；`Bash(flock *)` 放行後面的任意命令；`Bash(tee *)` 可寫到工作目錄外與 `.git/hooks/`；bypassPermissions 下 `Edit(out.txt)` 的 deny 擋不住 `> out.txt`、`tee out.txt`、`touch out.txt`。前三項在 FR-153-34、35；`>` 在 FR-153-31，`tee` 在 FR-153-35；`touch`、`cp`、`rm` 等檔案命令是否適用 `Edit` 的 deny 屬 REQ-298，本次沒有寫，請另行登錄。

**待裁決：**
1. deny、ask 比對 `bash -c`、`eval`、`find -exec` 內的純文字命令（FR-153-33，比 CC 嚴格）。建議核准：D-193、D-194 的解析器已能取出內層命令，而這是模型最容易無意間繞過 deny 的寫法。
2. 讀檔命令免詢問另立任務，不放進 D-219。建議核准：它會放寬自動執行的範圍，需要檢查路徑、選項與 git 設定，不應拖慢安全修正。

### excludedCommands 補測（sa，2026-12-23）
**Done：** REQ-073 FR-073-04、AC-073-05 已補，附 55 個寫法的實測表。Commit：54a7c89a6。

| 寫法 | CC 2.1.357 | 對目前實作的影響 |
|---|---|---|
| 引號外的反斜線、行末接續 | 引數中可離開沙箱；行末接續須在空白之後。命令名稱含反斜線、跳脫的反引號留在沙箱 | 可放寬 |
| `nice -n 10` | 可離開；`nice -n10`、`nice --adjustment=10`、`time -p` 留在沙箱 | 可放寬，只限列出的寫法 |
| 管線接 `sh`、`bash` | 一律留在沙箱，模式為 `*` 或另列 `sh *` 也一樣 | 維持從嚴；確認 `["docker *", "sh *"]` 沒有放行 |

前兩項只影響便利，不影響安全，可在 D-212 合入後再做。
