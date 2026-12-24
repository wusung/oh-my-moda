# REQ-329：以企業啟動器執行 ommd 的背景行程

**狀態：** 待 PM 審閱。
**來源：** https://code.claude.com/docs/en/corporate-launcher 、settings-reference 的 `processWrapper`、errors 的 launcher errors（2026-12-24 擷取）。實測：CC 2.1.357、ommd 0.10.0-rc.6，隔離 HOME、斷網、獨立 PID 命名空間、本機 stub。
**相關：** REQ-036（背景工作階段）、REQ-062（背景命令）、REQ-097／127（`/status`）、REQ-297 FR-297-10（專案層的危險變數）、REQ-320（執行 shell 命令，與本功能無關）。

# 功能描述
有些單位規定所有行程都要經由指定的啟動器執行，由它套用沙箱、網路管制或憑證。使用者自己輸入的 `ommd` 可以在 `PATH` 中包一層；但 ommd 自行啟動的背景行程直接使用執行檔路徑，不經過 `PATH`，因此繞過啟動器。本功能讓這些行程也經由啟動器執行。

# 使用者故事
- 管理者在 managed 設定指定啟動器後，`ommd --bg` 建立的背景工作階段也受單位的管制。
- 啟動器設定錯誤時，ommd 拒絕啟動背景工作階段並說明原因，不會在沒有管制的情況下執行。

# 現況與 Claude Code 行為
輸出在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/patrol-1224b/out/w-cc-*.txt`、`w-om-*.txt`，測試程式為 `h/w.py`。啟動器是記錄引數後 `exec "$@"` 的腳本；每組依序執行 `--bg hi`、`daemon status`、`-p hi`。

| # | 設定 | CC 的結果 |
|---|---|---|
| W1 | 使用者設定 `env` 的 `CLAUDE_CODE_PROCESS_WRAPPER` | 背景服務與每個背景工作階段都經由啟動器；`daemon status` 顯示 `launcher: <路徑>` |
| W2 | 使用者設定的 `processWrapper` 鍵 | 同 W1 |
| W3 | 兩者都設 | 使用變數 |
| W4 | 只在 shell 設變數 | 有效（文件說不足夠，因為既有的背景服務讀不到） |
| W5 | shell 與使用者設定 `env` 不同 | 使用設定檔 |
| W6 | shell 變數與使用者的 `processWrapper` | 使用變數 |
| W7 | managed 的 `env` 變數，使用者設定或 shell 另設 | 使用 managed |
| W8 | managed 的 `processWrapper`，使用者設定或 shell 另設變數 | **使用者的變數生效**，managed 被繞過 |
| W9 | 專案層的變數或 `processWrapper` | 忽略，不經啟動器 |
| W10 | `--settings` 檔的變數或 `processWrapper` | 背景工作階段不套用 |
| W11 | `<路徑> --profile "c c"`、JSON 陣列、以雙引號包住含空白的路徑 | 有效，引數依序放在 ommd 命令之前 |
| W12 | 路徑不存在、不可執行、只寫名稱、含 `;`、`[` 開頭但不是合法 JSON | `--bg` exit 1，說明變數名稱與原因，不啟動任何行程 |
| W13 | 空字串 | 視同沒有設定 |
| W14 | W12 的情況下執行 `-p` | 照常執行 |
| W15 | 啟動器另開子行程後自行結束，沒有 `exec` | `--bg` exit 0；4 秒後狀態仍是 `working`。文件說之後標示為失敗，訊息含 `must exec, not daemonize`（未觀察到） |

**ommd：** W1、W2、W9 與路徑不存在四種設定都沒有作用，`--bg` 照常執行，啟動器從未被呼叫，也沒有提示。
**原始碼（main）：** 以自己的執行檔啟動行程的位置有三處，都直接使用 `current_exe()`：`crates/oh-my-moda-cli/src/commands/background/daemon.rs:98`（工作行程）、`respawn.rs:99`、`attach.rs:33`。

# 功能需求（FR）
- **FR-329-01 範圍：** ommd 以自己的執行檔啟動新行程時，都由同一個函式建立命令，有設定啟動器時放在最前面。目前為上述三處；之後新增的（例如 REQ-084 的派發、更新後重新啟動）也使用這個函式。
  - 監督行程目前由 `fork` 產生，沒有重新執行檔案，仍在原行程的管制之下，不必另外處理。改為獨立執行時須經啟動器。
  - 不包含：使用者自己執行的 `ommd`、tmux 建立的視窗、Bash、hook、MCP 等其他程式。
- **FR-329-02 設定：** 環境變數 `CLAUDE_CODE_PROCESS_WRAPPER`，或設定鍵 `processWrapper`（字串），格式相同。沿用 CC 名稱，不另設 `OMMD_*`。
  - 只接受使用者層、managed 與 shell 環境變數。專案層、local 層忽略，資料夾已信任也一樣；寫入 debug log。`--settings` 忽略（W10）。
  - 空字串視同沒有設定。
- **FR-329-03 優先順序：** managed 的變數 ＞ managed 的 `processWrapper` ＞ 使用者設定的變數 ＞ shell 的變數 ＞ 使用者設定的 `processWrapper`。managed 的 `processWrapper` 優先於使用者的變數是 **ommd 自訂**（OQ-1），避免 W8 的繞過。
- **FR-329-04 格式：** 引數清單，不是 shell 命令。
  - 以空白分隔；雙引號內的空白保留；單引號是一般字元。
  - `[` 開頭時為 JSON 字串陣列。
  - 不展開變數與萬用字元。引號外出現 `;`、`|`、`&`、`$`、`(`、`)`、`` ` ``、`<`、`>` 時為設定錯誤。
  - 第一項必須是絕對路徑，指向可執行的一般檔案（可為連結）。
- **FR-329-05 執行：** 啟動器收到自己的引數、ommd 執行檔的絕對路徑、ommd 的引數，順序不變。環境變數、工作目錄與標準輸入輸出與沒有啟動器時相同，並包含生效的啟動器設定，讓工作行程再啟動 ommd 時也經過啟動器。
- **FR-329-06 不得略過：** 設定無效或啟動器無法執行時，不啟動該行程，也不改為直接執行。
  - `--bg`、`respawn`、`attach` 以 exit 1 結束；stderr 含設定名稱與原因。
  - `--bg` 必須在建立背景紀錄與 worktree 之前檢查。`respawn` 必須在停止原行程之前檢查，失敗時原工作階段不受影響。
  - `-p` 與互動模式不受影響（W14）。
- **FR-329-07 沒有 `exec` 的啟動器：** 啟動器結束，而 ommd 工作行程沒有回報已啟動時，該工作階段標示為失敗，說明啟動器必須以 `exec "$@"` 結束，並附上啟動器輸出的最後 20 行。啟動器留下的同一行程群組的子行程一併結束。等待上限 30 秒，逾時同樣標示為失敗（上限值為 ommd 自訂）。
- **FR-329-08 行程辨識：** 啟動器執行期間，執行檔還不是 ommd。REQ-036 的行程辨識（`identity.rs`）在這段期間不得把工作階段判為已結束，也不得結束不相關的行程。
- **FR-329-09 顯示：** 有設定時，`/status` 與 `ommd doctor` 顯示解析後的啟動命令與來源層級；設定無效時顯示原因。沒有設定時不顯示。啟動器的引數可能含憑證，**只顯示路徑與引數個數**（ommd 自訂，CC 顯示完整引數）。
- **FR-329-10 Windows：** 忽略設定，寫入 debug log（與 CC 相同）。

# 非功能需求（NFR）
- NFR-329-01：沒有設定時，啟動背景工作階段的行為與時間不變。
- NFR-329-02：錯誤訊息與日誌不含啟動器的引數與環境變數的值，路徑中的控制字元須轉義。
- NFR-329-03：usage.md 說明啟動器的規則：以 `exec "$@"` 結束、約 3 秒內完成、保留環境變數與工作目錄、不讀標準輸入、不輸出文字；並說明使用者自己輸入的 `ommd` 不在範圍內。

# 驗收條件（AC）
**環境：** 隔離 HOME、假金鑰、斷網、本機 stub、測試目錄內的啟動器腳本。managed 設定使用測試專用路徑或隔離的 `/etc`，不寫入真實 `/etc`。

- AC-329-01（FR-01、05）：W1、W2 → `--bg`、`respawn`、`attach` 各執行一次，啟動器都有紀錄，引數依序為 ommd 絕對路徑與原引數；工作目錄與 `T_X=1` 環境變數與沒有啟動器時相同；背景工作階段正常完成。
- AC-329-02（FR-02、03）：W3～W7 依表格的結果。W8 → 使用 managed 的啟動器。W9（資料夾已信任與未信任各一次）、W10、W13 → 啟動器沒有被呼叫。
- AC-329-03（FR-04）：W11 三種寫法 → 啟動器收到的引數為 `--profile`、`c c`。`'c c'` → 收到兩個引數 `'c`、`c'`。
- AC-329-04（FR-06）：W12 每一種 → `--bg` exit 1，訊息含設定名稱與原因；沒有新的背景紀錄、worktree 或行程；stub 收到 0 個請求。相同設定下 `-p hi` → exit 0。
- AC-329-05（FR-06）：工作階段執行中，把設定改為不存在的路徑後執行 `respawn` → exit 1，原行程仍在執行。
- AC-329-06（FR-07）：W15，以及啟動器印出 `BOOM` 後 exit 3 → 30 秒內 `ommd agents` 顯示失敗，`logs` 含 `exec "$@"` 的說明；後者另含 `BOOM`。測試結束後沒有殘留行程。
- AC-329-07（FR-08）：啟動器先 `sleep 3` 再 `exec` → 這段期間 `ommd agents` 不顯示已結束，之後正常完成。
- AC-329-08（FR-09、NFR-02）：啟動器引數為 `--token FAKE-SECRET` → `/status`、`doctor`、W12 類的錯誤訊息與日誌都沒有 `FAKE-SECRET`；前兩者顯示路徑與來源層級。

# 開放問題
| 編號 | 問題 | 建議 |
|---|---|---|
| OQ-1 | managed 只設 `processWrapper` 時，是否照 CC 讓使用者的變數生效（W8） | 不照。managed 的任一形式都優先。此設定用於強制管制，被使用者變數取代不合用途 |
| OQ-2 | FR-329-09 是否隱藏引數 | 隱藏。引數可能含權杖 |

# 不在範圍
VS Code 的 `claudeProcessWrapper`、Remote Control、`claude-cli://` 連結、代理團隊的分割視窗（ommd 沒有對應功能）；`CLAUDE_CODE_SHELL_PREFIX`。

# 相依與建議
- 沒有前置。FR-329-08 與 REQ-036 的背景行程修改同一批檔案，排程時避免並行。
- 建議 P3、M，不綁版本。需求來自企業部署，目前沒有使用者提出。

# 未測
macOS；CC 的 W15 在 4 秒之後的狀態；`/status` 的 Self-exec 列（文件）。
