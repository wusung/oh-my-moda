**Task ID:** D-433
**From:** lead　**To:** swe-20262792
**執行者：swe-20262792**
**優先度：** High，安全。排在 D-353、D-345 之前
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792`（`<wt>`，已從 main 建好）

# 家目錄可寫時，沙箱命令可以建立原本不存在的憑證與授權檔

## 問題（你在 D-429 的讀碼結果，尚未實測）

`tool/sandbox/mounts.rs` 的 `Kind::Hidden` 對不存在的路徑直接略過（「沒有內容可遮」）。`allowWrite` 含家目錄時，沙箱命令可以建立 `~/.config/ommd/remote-authorized-keys`，等於自行加入遠端控制金鑰。

## 做法（路徑根 `<wt>/oh-my-moda/crates/oh-my-moda-agent/src/tool/sandbox/`）

1. 先寫重現測試並單獨 commit。重現不了就停下回報，不改產品。
2. 以下位置不存在、且位於可寫範圍內時，改用唯讀佔位擋住建立（沿用 `read_only` 與 `placeholder` 機制）；已存在時維持現行的隱藏：
   - `credentials.rs` `CATEGORIES` 中 `ommd` 與 `Claude Code` 兩組的全部檔案；
   - `~/.ssh`（目錄，`Mark::Dir`）：可以建立 `authorized_keys` 就能取得登入權。
3. 佔位內容要對主機端無害：`remote-authorized-keys` 用註解佔位（該檔接受 `#` 註解），JSON 檔用 JSON 佔位。逐一核對每個檔的讀取端遇到佔位內容時，行為與「檔案不存在」相同；不同的列在 Reply，並改用合適的內容或種類。`~/.ssh` 佔位的權限要是 0700。
4. 主機端同時執行登入、`mcp add` 或自行建立 `~/.ssh` 內容時，寫入要成功，命令結束後不可刪除使用者的內容。
5. 信任來源的 `allowWrite` 明確列出該位置時照舊可寫（`Credentials::writable`），不加佔位。注意 `accepted` 要求路徑存在：不存在而明確列出時也要能建立。
6. 使用者自己的 `denyRead` 不在本單範圍，行為不變。其他服務（`.aws`、`.gnupg`、`.terraformrc` 等）不加，列在 Reply 供 pm 裁決。

## 必過測試（前綴 `d433_`）

- 真 `bwrap`：家目錄可寫，上述位置不存在 → 建立失敗，命令結束後不存在；同一命令寫 `~/plain.txt` 成功（對照）。`~/.config/ommd`、`~/.claude`、`~/.ommd` 本身也不存在時，先 `mkdir -p` 再寫，同樣擋下。
- 已存在 → 仍然讀不到內容，也不能改寫。
- 明確列在使用者層 `allowWrite` → 可建立。專案層列出 → 仍擋下。
- 命令執行期間主機端寫入 → 成功，結束後內容仍在。
- 家目錄不可寫 → 家目錄沒有多出佔位。

## 步驟與限制

- 一律隔離 HOME 與暫存目錄，先斷言目標在暫存目錄內；不讀取、不碰真實的 `~/.ssh`、`~/.claude`、`~/.config`、`~/.ommd`。金鑰一律假值。
- 本機只跑 `check`（`-p oh-my-moda-agent -p oh-my-moda-cli --tests`）與 `<wt>/scripts/py/module_lint.py`，通過才 commit（`D-433:`，只加明確檔案）。測試走 `quick_test.py`，項數大於 0。
- `<wt>/docs/usage.md` 補說明（標「v0.12.0 起，尚未出版」），做法記在 `<wt>/docs/notes/swe/D-433.md`。
- 不執行 `task_pr.py`、不合併、不移除 worktree。完成後寫 Reply，通知 lead。

## Reply

**Done：**（lead 2027-01-01 08:40 結案）PR #1190 已開，review PASS、CI 通過，等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1190-review.md`。以下為先前紀錄。

### Lead 審查 56aa4fdab（重現測試，2027-01-01）：通過，接著改產品

- 八個位置、父目錄存在與不存在、已存在、使用者層與專案層明列、命令執行期間主機端寫入、家目錄不可寫都有涵蓋，對照只差一個條件。
- 送審時附上修正前失敗的實際輸出，以及各檔讀取端遇到佔位內容時的行為核對表。

### Lead 補充（architect 第六輪，2027-01-01）：改產品前先看

依據 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/MERGE-ORDER-20270101/order.md` A.2「D-433 接在後面時」：

- `read_only` 查不到種類就會用 JSON 檔佔位。每個新位置都要自己登記種類：`~/.ssh` 用 `Mark::Dir`，`remote-authorized-keys` 用註解檔。
- SA-366（#1097）會在 `ommd` 那一組加入**目錄** `.ommd/chatgpt`，合入後要登記 `Mark::Dir`。做法要讓 `CATEGORIES` 新增項目時若沒有指明是檔案或目錄，編譯或單元測試就會失敗，不要靠記得去補。
- `~/.ssh` 的 0700 只能套在它自己身上，不可套用到所有 `Mark::Dir`。

### Lead 補充（triage 讀碼提出，未實測，2027-01-01）：並行缺口，本單一併處理

`credentials::plan` 以「是否存在」決定掛載方式。命令 A 建立的佔位檔，會讓同時執行的命令 B 判為「已存在」而改走 `Hidden`；B 沒有持有該佔位的共享鎖。A 結束時刪除佔位，B 的掛載隨之失效，B 就能建立該檔。

1. 先補重現測試（真 `bwrap`）：A 先執行並停住 → 啟動 B 並停住 → A 結束 → B 嘗試建立 `~/.config/ommd/remote-authorized-keys` 與 `~/.ssh/authorized_keys` → 必須失敗，B 結束後不存在。對照：B 單獨執行時的結果相同。
2. 修法：判斷「已存在」時，內容或標記是 ommd 佔位的要視同不存在，走佔位路徑並加入共享鎖（`placeholder.rs` 既有的加入流程）。兩個 ommd 行程同時執行時也要成立。
3. 主機端讀取：`~/.ommd/.credentials.json` 出現佔位時，`readable_store_path` 只看新檔是否存在，只有舊檔 `~/.moda/auth.json` 的使用者會暫時讀到空內容，等於被登出。要讓讀取端把佔位視同不存在，並加測試。

### Lead 轉知（triage 核對，2027-01-01）

未 commit 的 `Policy::new` 已有 103 行，超過單一函式 100 行上限。commit 前請把憑證佔位的部分抽成獨立函式；D-431 之後也會在這裡加判斷，抽出來可減少衝突。

### Lead 審查 b2daf7630（2027-01-01）：做法通過，補一項測試

- 種類沒有預設值、佔位一律共同持有、`~/.ssh` 的 0700 只套自身、佔位憑證庫視為不存在，都符合要求。憑證庫實際以多行格式寫入，不會與佔位內容相同。
- **補測試：** `allowWrite` 同時列 `~/` 與 `~/.ssh/known_hosts`，兩者都已存在 → `known_hosts` 仍可寫；對照同目錄的 `config` 不可寫。新增的唯讀掛載可能蓋掉使用者明列的子路徑，不過就修正順序。
- 送審時附修正前失敗的輸出、`d433_` 結果，以及 `d429_`、`sa353_` 回歸結果。
- 筆記中「改名寫入會卸下沙箱內掛載」由 lead 另派 triage 實測，不在本單處理。
- 與 D-429、D-426 的衝突由後合入者解。

### Lead 審查 ad5d1da32（2027-01-01）：通過，放行

請以 Bash 背景執行 `bash /tmp/lead-pr3/restart.sh d433`，先停掉你自己在這個 worktree 的 `d433_` 測試。修正前（`D-433-red`）的失敗輸出出來後補在這裡。

### swe-20262792（2027-01-01）：修正前結果（`56aa4fdab`，run 53021630557）

`d433_` 2 passed、3 failed，沒有 SKIPPED。
- `d433_absent_files_cannot_be_created`：`parents=true .config/ommd/remote-authorized-keys：應得到錯誤`（寫入結束碼 0）。
- `d433_only_the_users_allow_write_opens_a_location`：`user=false` 時檔案被建立。
- `d433_host_writes_during_a_command_survive`：`~/.ssh` 沒有佔位（`None`，預期 0700）。
- 通過的 2 項是對照（已存在仍隱藏、家目錄不可寫沒有佔位）。
- 並行與 `known_hosts` 兩項是之後加的，沒有修正前結果。`d429_` 回歸：本分支沒有 D-429 的測試，未跑。
