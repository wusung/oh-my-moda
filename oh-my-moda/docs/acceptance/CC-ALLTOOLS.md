# 驗收實測 CC-ALLTOOLS（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-250-cc-all-tools.md；部署 ommd @ 95ff870c；qa 實測 2026-12-14 22:57:15；腳本 oh-my-moda/tests/acceptance/CC-ALLTOOLS.sh）
| # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 實測結果 |
|---|---|---|---|---|
| 1 | AC-250-R04：--tools "" ＝無內建工具，空值拒絕 exit 2 | `timeout 60 ommd --tools "" </dev/null 2>&1` | exit 2，訊息："invalid value '' for '--tools <TOOLS>': --tools requires at least one tool name" | ✅ |
| 2 | AC-250-R04：--tools "bogus" ＝stderr 列有效名稱、exit 2 | `timeout 60 ommd --tools "bogus" </dev/null 2>&1` | exit 2，訊息："ommd: no prompt given and stdin is not a terminal..."（未列有效工具名） | ❌ |
| 3 | AC-250-R01 總表列齊 9 種 Claude Code 內建工具 | 讀取 REQ-250 §2 | REQ-250 §2 總表列 9 種工具（Read/Write/Edit/Bash/Glob/Grep/WebFetch/TodoWrite/NotebookEdit） | ⏭ |
| 4 | AC-250-R02 每缺口皆有對應 FR 與 AC | 讀取 REQ-250 §5 | REQ-250 §5 各缺口（Read/Write/Edit/Bash/Glob/Grep/WebFetch/TodoWrite/NotebookEdit）皆有 FR/AC | ⏭ |
| 5 | AC-250-R03 工具非預設啟用（受 --tools/settings tools 管轄） | 讀取 REQ-250 §4 | REQ-250 §4：工具非預設啟用；預設僅 bash＋非重疊內建工具 | ⏭ |
| 6 | AC-250-R05 互動模式與 -p 預設行為一致；停用工具被呼叫時回報明確錯誤 | 讀取 REQ-250 §6 R05 | 依賴 REQ-016 (--tools 旗標) 實作，尚未完成 | ⏭ |
| 7 | AC-250-R06 swe 日常必需六件套（Read/Edit/Write/Grep/Glob/Bash）行為對齊 | 讀取 REQ-250 §5 FR-250-01～06 | REQ-250 §5 列六件套 FR | ⏭ |

## 不符合與疑點
- #2 ❌：`--tools "bogus"` 回 exit 2 但 stderr 未列有效工具名，僅提示互動模式用法；因 REQ-016 (`--tools` 旗標實作) 尚未完成（REQ-250 §3.1 註明 main.rs 無此 arg）。
QA 實測：FAIL（待 PM 判定）

## PM 判定（2026-12-15 14:13:18）
- 核對結果：qa 證據充分。條件 #1 ✅（--tools "" 空值拒絕 exit 2）；條件 #2 ❌（--tools "bogus" 回 exit 2 但 stderr 未列有效工具名，僅提示互動模式用法）；條件 #3–7 ⏭（依賴 REQ-016 --tools 旗標，未測試）。REQ-250 §6 AC-250-R04 要求未知工具名 fail-closed（exit 2，stderr 列出有效名稱），程式未做到（main.rs 無 --tools 旗標，REQ-016 未完成）。
**分類：** 實作缺陷 —— REQ 與驗收條件清楚，只是程式未實作 --tools 旗標，導致未知工具名未 fail-closed 列出有效名稱。
ACCEPTANCE FAIL

## PM 判定（2026-12-23，v0.9.0-rc.9，b192613bb）

- 回歸的 2 PASS 不採計：腳本 #1、#2 仍以結束碼 2 為通過，但 AC-250-R04 已於 2026-12-20 改為對齊 Claude Code（結束碼 0，未知名稱靜默忽略）。
- PM 實測 rc.9（sha256 開頭 0e633a9f2dca，隔離 HOME、假金鑰）：`--tools ""`、`--tools "Bogus"`、`--tools "Read,Bogus"` 都是結束碼 2 並報錯，不符 AC-250-R04。
- #3～#7 為 SKIP，本版沒有驗證，不宣稱通過。
- 修正由 SA-017（REQ-016 AC-016-01、05）處理，本項不重複派工。使用者看到的是明確錯誤，不會誤執行，不擋 v0.9.0。
- 請 qa 在 SA-017 合入後依新條文改寫腳本，並補 #5、#6 的實測。

ACCEPTANCE FAIL

## 重驗（部署 ommd @ 1ff1828ae，版本 0.0.0-main.g1ff1828ae；qa 實測 2027-01-01）

- 命令：`bash /home/ubuntu/Workspace/ommd-sandbox/qa-run.sh CC-ALLTOOLS /home/ubuntu/.cargo/bin/ommd ""`（清空環境、假 HOME、127.0.0.1 stub；`-p` stream-json 與 tmux 互動）。
- log：`/home/ubuntu/Workspace/ommd-sandbox/q/TgQi/log`。結果 **PASS 13、FAIL 0、SKIP 3**（rc=0）。
- 合入核對：SA-017 PR #797（624e422bc）在 1ff1828ae 內。
- 腳本改寫（tests/acceptance/CC-ALLTOOLS.sh）：新增 AC-250-R03（2026-12-31 修訂）與 AC-250-R05 的實跑；工具名比對不分大小寫（usage.md `--tools`）；`-p` 與互動的預設清單只容許 `EnterPlanMode`、`ExitPlanMode` 的差異（usage.md「`-p` 不提供」，D-065）。

| # | 驗收條件 | 情境 | 真實輸出摘要 | 實測結果 |
|---|---|---|---|---|
| 1、2 | AC-250-R04 | `--tools ""`、`"Bogus"`、`"Read,Bogus"` | 結束碼皆 0；init 與送模型的工具依序為 `[]`、`[]`、`['read']`；無錯誤輸出 | ✅ |
| 5 | AC-250-R03 預設含 Read、Write、Edit、Glob、Grep、Bash、WebFetch | 不給 `--tools` | init 18 個工具，七項皆在（實際字串為小寫） | ✅ |
| 5 | AC-250-R03 `--tools default` 與不給相同 | 兩次 `-p` | init 清單逐項相同、送模型清單相同 | ✅ |
| 5 | AC-250-R03 對照 | `--tools "Bash"` | init 與送模型皆為 `['bash']` | ✅ |
| 6 | AC-250-R05 互動與 `-p` 一致 | 不給／`Read`／`Bash` | 不給時互動 20 個、`-p` 18 個，差異只有 `EnterPlanMode`、`ExitPlanMode`；`Read`、`Bash` 兩邊相同 | ✅ |
| 6 | AC-250-R05 停用工具回明確錯誤、迴圈繼續、不 panic | `--tools Read`，stub 呼叫 `bash`（`-p` 與互動） | 未執行、is_error=True、「No such tool available: bash. bash is disabled for this session, in subagents as well as here.」、之後到達 STUB-DONE、無 panic | ✅ |
| 6 | 對照 | 同一呼叫改 `--tools Bash`（`-p` 與互動） | 實際執行、is_error=False | ✅ |
| 3、4 | AC-250-R01、R02（文件條件） | - | 本輪未驗 | ⏭ |
| 7 | AC-250-R06 六件套行為對齊 | - | 本輪未驗 | ⏭ |

### 疑點（不計入上表結果，請 PM 認定）

1. 工具名對外為小寫（init、送模型皆為 `bash`、`read` 等）。REQ-250、REQ-016 FR-016-09 寫的是 CC 寫法。此項屬 D-069（backlog Pending）。
2. `--tools Bash` 啟用時，模型以 `Bash`（CC 寫法）呼叫會被拒絕，訊息卻是「Bash is disabled for this session」，與實際啟用狀態不符。同屬 D-069 後果 (3) 的範圍（該列記載的舊訊息為 `Tool <名稱> not found`）。
3. 互動模式的預設清單比 `-p` 多兩個 plan mode 工具；本次依 D-065 與 usage.md 視為刻意差異。

QA 實測：PASS（待 PM 判定）

## PM 判定（2027-01-01，重驗）

**判定版本：** 0.0.0-main.g1ff1828ae

- AC-250-R03～R05：通過。
- AC-250-R01、R02：PM 讀 REQ-250 §2、§5 核對，通過。
- AC-250-R06：未驗。qa 依 §5.1～5.6 的 AC 補測，或逐工具引用已通過的驗收檔。
- 工具名大小寫歸 D-069，不擋本項。

暫緩判定（待 R06）

## 重驗（AC-250-R06 補測；部署 ommd @ 1ff1828ae，版本 0.0.0-main.g1ff1828ae；qa 實測 2027-01-01）

- 命令：`bash /home/ubuntu/Workspace/ommd-sandbox/qa-run.sh CC-ALLTOOLS /home/ubuntu/.cargo/bin/ommd ""`。
- log：`/home/ubuntu/Workspace/ommd-sandbox/q/fkYY/log`。全支結果 PASS 26、FAIL 11、SKIP 2（R03～R05 仍全部通過；SKIP 為 R01、R02，PM 已核對）。
- 方法：依 REQ-250 §5.1～5.6 的 19 條 AC 逐條實跑，未引用其他驗收檔。`-p --permission-mode bypassPermissions`，本機 stub 模型（非 Claude 模型名 `moda`）呼叫工具，以 tool_result 與磁碟內容判定。
- 送給模型的參數（init 之外的實際 schema）：read `path, offset, limit`；write `path, content`；edit `path, old_string, new_string, replace_all`；bash `command, timeout, run_in_background`；glob `pattern`；grep `pattern, path`。AC 中不在 schema 的參數（`path`、`limit`、`head_limit`、`-i`、`description`）仍由 stub 傳入，看實際行為。

| AC | 情境 | 真實輸出摘要 | 實測結果 |
|---|---|---|---|
| AC-250-01-01 | read `offset=5, limit=10` | 恰回第 5～14 行，行號 5～14 | ✅ |
| AC-250-01-02 | read 不存在的檔 | is_error，「File does not exist: no-such.txt」，迴圈繼續 | ✅ |
| AC-250-01-03 | `--tools ""`／`--tools Read` | init `[]`／`['read']` | ✅ |
| AC-250-02-01 | 沒讀過就覆寫既有檔 | `{"success":true}`，內容被覆寫。對照：先 read 再寫成功 | ❌ |
| AC-250-02-02 | 寫新檔（含中文、tab、無結尾換行） | 內容逐字相同 | ✅ |
| AC-250-02-03 | 父目錄不存在 | `{"success":true}`，目錄與檔案被建立，沒有錯誤 | ❌ |
| AC-250-03-01 | 唯一 `old_string` | 只改該處 | ✅ |
| AC-250-03-02 | `replace_all=true` | 三處全部替換 | ✅ |
| AC-250-03-03 | `old_string` 不存在 | is_error，內容不變 | ✅ |
| AC-250-03-04 | 沒讀過就 edit；`cat 檔 \| head` 後 edit | 兩者都 `{"success":true}`、內容已改。對照：先 read、先 `cat` 成功 | ❌ |
| AC-250-04-01 | `timeout=5` 跑 `sleep 60` | 30.3 秒才結束，「Command timed out after 30s (limit set by OMMD_BASH_TIMEOUT_SECS)」。對照 `sleep 1` 正常 | ❌ |
| AC-250-04-02 | `run_in_background=true` 跑 `sleep 8` | 0.1 秒回傳。對照不帶參數 8.1 秒 | ✅ |
| AC-250-04-03 | 帶 `description` | 互動執行畫面、權限詢問畫面、debug log 都沒有該字串（只寫入假 HOME 的會話紀錄） | ❌ |
| AC-250-05-01 | glob `*.rs`、`path="src"` | 回 `["top.rs"]`，`path` 被忽略，應為 src/a.rs | ❌ |
| AC-250-05-02 | git repo 內 `.gitignore` 列 `ignored.rs` | 回 `["ignored.rs","kept.rs"]` | ❌ |
| AC-250-05-03 | `limit=5`，共 8 檔 | 回 8 個 | ❌ |
| AC-250-06-01 | grep `head_limit=10`，共 15 筆 | 回 15 筆（皆帶行號） | ❌ |
| AC-250-06-02 | grep `-i` 搜 `todo`（檔內為 `TODO`） | 0 筆，`-i` 被忽略 | ❌ |
| AC-250-06-03 | 無匹配 | `{"matches":[]}`，無 panic | ✅ |

### 不符合與歸因

小計：19 條 AC，✅ 9、❌ 10。

- AC-250-02-01、03-04：產品未實作先讀後改；已登錄 D-338（backlog Pending）。
- AC-250-04-01：前景 `timeout` 參數不生效。usage.md「Bash 背景執行」寫 `timeout` 僅在 `run_in_background` 時有效、前景由 `OMMD_BASH_TIMEOUT_SECS` 決定，與 FR-250-04-01 衝突，請 PM 認定以何者為準。
- AC-250-02-03、04-03、05-01～03、06-01、06-02：產品行為與 §5 條文不符；本次未在 backlog 查到對應的缺陷列。
- 另記：read／write／edit 的路徑參數名為 `path`，AC-250-01-01 寫 `file_path`（本次以 schema 的 `path` 呼叫；`file_path` 呼叫未測）。

QA 實測：FAIL（待 PM 判定）

## PM 判定（2027-01-01，R06）

**判定版本：** 0.0.0-main.g1ff1828ae

- 缺陷：02-01、03-04（D-338）；04-01、04-03（D-391）；05-01（D-392）；06-01、06-02（D-393）。
- 04-01：以 REQ 為準（照 CC），usage.md 要改。
- 02-03、05-02、05-03：條文可能與 CC 不符，sa 實測後裁決，暫不登錄缺陷。

ACCEPTANCE FAIL
