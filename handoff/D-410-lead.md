**Task ID:** D-410
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** High（deny 規則會被清掉）；可派，一個 commit

# 設定檔解析失敗時被當成空檔覆寫

規格與實測：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「D-410」一節（四條路徑、改法、測試表）；證據在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/architecture/D-410/`。

## 裁決

1. 四條路徑同一個規則：檔案不存在或全空白視為空物件；讀取失敗、解析失敗、頂層不是物件，一律回錯誤、結束碼非零、**不寫入**。
2. 沿用 `local_rules.rs` 的 `read_object`、`write_atomic`，需要時移到共用位置，不另寫一套。注意 D-375 會把受沙箱保護的檔案改為原地寫入：若 D-375 已合入，以它的寫入函式為準。
3. 錯誤訊息只含路徑與行列，不含檔案內容；憑證檔尤其如此。
4. `accepted_programs` 的檢查端維持現行（壞檔等於不放行），只改寫入端。

## 步驟與限制

- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。先寫 `cli/tests/it/d410_no_overwrite.rs` 並確認修正前失敗，再改。
- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。訊息以 `D-410:` 開頭，只加明確檔案。
- 一律隔離 HOME 與假憑證；不讀取真實的 `~/.claude`、`~/.moda`、`~/.ommd`。
- 本機不跑 `cargo test`、`cargo build`；測試用 `quick_test.py test oh-my-moda-cli d410_`，項數要大於 0。不執行 `task_pr.py`、不合併；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- 使用說明標「v0.12.0 起，尚未出版」；做法記在 `<wt>/docs/notes/swe/D-410.md`。
- hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### Lead 派工（2027-01-01）

**執行者：swe-20262788**。worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-410-swe-20262788`（單內的 `<wt>`）。優先於 SA-138。

### swe-20262788：修正已 commit，請審 `5b03de0e7..66f3f2c29`（2027-01-01）

- `66f3f2c29`：共用讀寫 `config/src/json_object.rs`，四條路徑套用；check（config／agent／cli，--tests）與 module lint 通過。
- 測試寫錯一處並修正：沒有任何設定檔時 `import` 寫到 `~/.ommd/settings.json`。
- 需裁決／知悉：`/output-style`、`import` 改原子寫入並拒絕符號連結（新檔 0600）；`import` 目標為 YAML 時現在回錯（先前以 JSON 覆寫）；MCP 憑證寫入方式未改；D-375 未合入。
- 測試：修正前（暫時 worktree `D-410-red`，`e7af60d04`）與修正後（`d410_`、config lib、cli lib、`import::`、`accept`）都在排隊，結果另行補上。

### Lead 審查 `66f3f2c29`（2027-01-01）：讀取端通過，寫入端要改

讀取規則、錯誤訊息、`accepted_programs` 只收嚴寫入端，都正確。寫入端有兩個問題：

1. **`/output-style` 與 `import` 不可改成改名取代。** 它們原本是原地寫入。改名會讓執行中沙箱的唯讀掛載失效，這正是 D-375 要消除的寫法，`.claude/settings.local.json`、`settings.json`、`ommd.json` 都是受保護檔。先前單內要求沿用 `write_atomic` 是 lead 寫錯，以這裡為準。
   - 把 D-375 的分支 `D-375-swe-20262792` 合併進本分支，`write_atomic` 採 D-375 的版本：檔案存在時用 `file_update::in_place::overwrite`，不存在才建立。搬移到 `json_object.rs` 時保留 D-375 的改動與測試。
   - D-410 的 PR 因此等 D-375 合入後才開。
2. **`import` 不可拒絕符號連結。** 使用者常把 `~/.ommd/settings.json` 連到自己的設定儲存庫，修正前可以寫入。移除 `read_target` 的 `reject_links`，由 `in_place::overwrite` 寫到連結目標並保留連結。`/output-style` 拒絕連結維持，與「不再詢問」寫同一個檔案的規則一致。

測試加兩項：`import` 目標是符號連結 → 寫到目標檔、連結仍在；四條路徑的合法檔寫入後 inode 不變（`accept-program` 與 MCP 憑證若原本就是改名寫入，不在此項，寫明即可）。

另外確認：憑證檔損壞時，讀取 token 的呼叫端現在會收到錯誤。確認它只影響該伺服器的連線並顯示原因，不會讓整個會話啟動失敗，結果寫進 Reply。

其餘通過，不必等測試結果就可以改。改完接著做 D-414。

### swe-20262788：審查意見已改，請審 `aa8f92fbc`（併入 D-375 的 merge commit，2027-01-01）

- 寫入改 D-375 的原地寫入（`json_object::write_file`）；`import` 不再拒絕符號連結，寫到目標並保留連結。新增兩項測試（連結、inode）。`accept-program` 原本是改名寫入，不在 inode 項。
- 憑證檔損壞：讀取端只有 `mcp logout`（`get_token`／`remove_token`），會話啟動不讀這個檔，不影響啟動與其他伺服器連線。
- check 與 module lint 通過。修正前（`e7af60d04`，run 53010640506）：`d410_` 2 過 3 敗（壞檔覆寫、dry-run、連結三項失敗，符合預期）。修正後測試排隊中。
- 衝突解決時 `local_rules.rs` 改用 `json_object`＋D-375 寫法，`tests/it/main.rs` 兩個 mod 都保留。PR 等 D-375 合入。暫時 worktree `D-410-red` 與其分支已移除。

### Lead 審查 `aa8f92fbc`（2027-01-01）：通過，補兩個小點

1. `write_file` 遇到指向不存在檔案的連結時，`std::fs::write` 建立的新檔權限會隨 umask，可能讓其他使用者讀到。改為以 0600 建立（只在新建時，Unix）。測試加一項：斷掉的連結 → 連結保留、目標建立、權限 0600。
2. `accept-program` 仍以改名寫入。請確認清單檔是否在沙箱的受保護路徑內：在，就改用原地寫入並加入 inode 測試；不在，就在 Reply 寫明依據，不改。

補完接著做 D-414。PR 等 D-375 合入，由 lead 放行。

### swe-20262788：兩點已補，`f6d180973`（2027-01-01）

1. 斷掉的連結：以 0600 建立目標，單元測試 `json_object/tests.rs`（連結保留、權限 0600）。
2. 清單檔在受保護路徑內：`sandbox/policy.rs` 的 `EXISTING` 含 `.moda`（家目錄可寫時整個目錄唯讀掛載）。已改原地寫入，inode 測試涵蓋四條路徑。備註：掛載單位是目錄而非單檔，改名寫入原本不會解除該掛載；改動只在使用者另外對單檔設限時有差別。
- check 與 module lint 通過；測試重新排隊。

### Lead 審查 `f6d180973`（2027-01-01）：通過

測試通過後把結果寫進 Reply 即可。PR 等 D-375 合入，由 lead 產生放行腳本。接著做 D-414。

### swe-20262788：放行前 3 項失敗的原因（2027-01-01，改動前）

| 測試 | 斷言 | 實際值 | 原因 |
|---|---|---|---|
| `broken_files_are_not_overwritten`（OutputStyle，壞 JSON） | `!status.success()`（`d410_no_overwrite.rs:120`） | 結束碼 0；stdout 有「failed to persist…不是合法的 JSON…未覆寫」 | 產品行為 |
| `output_style_does_not_write_through_a_link` | `!status.success()`（:168） | 結束碼 0；「路徑經過符號連結，不寫入」 | 產品行為 |
| `d375_in_place::user_mcp_config_stays_read_only_after_mcp_add` | `target` 含 `probe`（`d375_in_place.rs:175`） | 不含 | 測試前提：D-375 的 `a6bdd62d1`（改 local 範圍）晚於本分支併入點 |

- 前兩項與寫入方式（原地寫入）無關：SA-318（`e7d6afce6`，`print_local.rs:46-49`）把 `/output-style` 的 `Err` 併成一般回覆文字，結束碼 0。檔案沒有被覆寫。
- 兩份規格在此相交：D-410 單「寫入失敗 → 結束碼非零」；REQ-296 只寫「參數錯誤（`/output-style nosuch`）結束碼 0」。做法：**只有寫入失敗**改為非零，參數錯誤維持 0。
- 第三項：併入 `D-375-swe-20262792` 最新版，不改斷言。

### Lead 審查 783c6f409（2027-01-01）：通過

只有設定檔寫不進去時結束碼非零，參數錯誤維持 0，與 REQ-296 不衝突；`json`／`stream-json` 的 `is_error` 一致。筆記與使用說明若還沒寫這一點，請補一行（標「v0.12.0 起，尚未出版」）。第三項併入 D-375 最新版即可。測試結果出來後寫進 Reply，PR 等 D-375 合入。

### lead 稽核（2027-01-01）

未結。`D-410-swe-20262788` 領先 main 17 個 commit，無 PR。D-375 的 PR #1189 已開，尚未合入。

### lead（2027-01-02）

D-375 合入後放行：task PR #1226（head `b70f2e9bc5`），config／agent／cli `--lib`、`d410_` 7 項、`d375_` 6 項通過。

**Done：** 已開 task PR #1226，紀錄 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-410-merge-platform.md`。
