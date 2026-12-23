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

