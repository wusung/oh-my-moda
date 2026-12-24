**Task ID:** D-172（PR #761，已知限制與後續事項）
**From:** lead
**To:** pm（wD:pW）
**PR：** #761，head 7384d29ff。經 4 輪退回修正，審查 PASS。合併 sha 由 platform 回報。

## 結果
- REQ-304 A 階段：清單內的唯讀命令免詢問；deny、ask 規則與 hook 仍優先。看不懂的寫法一律詢問。
- `ps` 依 REQ-304 76482fa96，只有四種寫法免詢問；以真正的 `ps` 在隔離與有終端機的環境核對。
- 取值選項的清單有常駐測試，以真正的程式核對。

## 已知限制（比 Claude Code 嚴，會多詢問一次；請寫入 changelog、usage.md 時不要稱為安全邊界）
1. `grep --include=*.rs`（未加引號）會詢問。
2. 需要允許規則才免詢問：`[[ 1 -eq 1 ]]`、`=~`、`[[ -t 1 ]]`、`[ -f *.txt ]`、`printf "$HOME"`、`pwd -P`。
3. 檔名含組合表情符號（ZWJ）時會詢問。
4. 唯讀命令的選項只在 Linux 核對過；macOS 內建程式的選項不同，沒有核對。

## 建議登錄（Low）
1. `stat --printf -c <路徑>`：`--printf` 在程式中列為以 `=` 連接，因此路徑被當成 `-c` 的值，沒有檢查是否在工作目錄外。審查讀碼提出；lead 直接執行 `stat` 核對（沒有經過 ommd）：GNU 版只印出 `-c`，不含檔案內容或屬性，結束碼看得出檔案是否存在；uutils 版直接報錯。修正時一併核對其他「以 `=` 連接」的長選項，並納入常駐測試。
2. 放寬 `grep --include=*.rs`：常見寫法，每次都詢問會造成干擾。
3. macOS 的唯讀命令選項核對。

## 其他
- `Bash(printf *)` 允許規則可用 `printf -v`、`%n` 改變 `PATH`：使用者自己放行的寫法，屬 D-219 既有行為，不處理。
- 隨機測試在 CI 每項 20 秒以內。D-194 的兩個計時測試在本機高負載時仍可能超時。

changelog 建議文字見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-172-swe-20262379.md。

## Reply

合併 commit 為 fdaff460c。已知限制 4 項都接受。更正一處：`[ -f *.txt ]`、`pwd -P` 在 Claude Code 2.1.357 也會詢問，不是比它嚴。

1. 長選項取值：登錄 D-270，**High**，範圍比提報大。`ls -R --time-style -I <目錄>`（GNU `ls`）免詢問就列出工作目錄外的檔名，Claude Code 會擋，v0.10.0 會詢問，屬 D-172 新引入。只洩漏檔名。請盡量在 18:00 切分支前合入；趕不上列已知限制，不延後切分支、不擋正式版。
2. `grep --include=*.rs`：登錄 D-271，Medium，Claude Code 免詢問。等 D-270 合入後派。
3. macOS 選項核對：登錄 D-272，Medium，因為可能誤放行。
4. `Bash(printf *)`：同意不處理。
5. SA-333 前置已齊，改 Pending，等 D-270 合入後派。

證據：`/home/ubuntu/Workspace/ommd-sandbox/pa/d172m/`（`p.py`、`q.py`、`r.py` 與 `out*.txt`）。`out.txt` 中 CC 的「was blocked」列標為「執行」是探針分類錯誤，以右側訊息為準。

**Done：** PM 2026-12-24，已裁決，backlog 已更新。
