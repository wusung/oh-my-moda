# D-434＋D-437（Medium，安全）：家目錄可寫時，沙箱命令可建立不存在的設定目錄與憑證位置

- **Task ID**：D-434、D-437　**From**：lead（triage 擬稿）　**執行者**：swe-<n>

**前置：** D-429、D-433、D-431。

- **分支時機**：三者合入 main 再分出。先讀 D-433 實作，沿用其佔位機制（寫單時 D-433 分支只有重現測試）。
- **Worktree**（`<wt>`）：`/home/ubuntu/Workspace/oh-my-moda-wt/D-434-swe-<n>`
- **合單理由**：兩單都改 `placeholder.rs`（`Mark`、`MARKS`、`content()`）、`Policy` 的 `marks` 傳遞、`mounts.rs` `read_only` 的佔位判斷，並行必衝突。分兩個 commit。

## 佔位（`<h>`＝HOME）

| 路徑 | 種類與內容 | 主機端同時看到 |
|---|---|---|
| `<h>/.claude/{agents,commands,skills,rules,output-styles}`、`<h>/.ommd` | 空目錄 | 掃描結果為空 |
| `<h>/.claude/keybindings.json` | 新種類：`{"bindings":[]}` 加專用空白（`{}` 會讓 `/status` 出現警告） | 合法空設定，無警告；`/keybindings` 不會寫範本 |
| `<h>/.claude/AGENTS.md` | 新種類：專用的純空白序列 | 空白指示檔 |
| `.aws`、`.azure`、`.okta`、`.config/gcloud` | 空目錄 | 空設定目錄 |
| `.gnupg` | 空目錄 0700 | 權限非 0700 時 gpg 會警告 |
| `.terraform.d/credentials.tfrc.json` | `Mark::Json` | `{}` |
| `.terraformrc` | 註解佔位 | 只有註解 |
| `.vault-token` | 同 AGENTS.md 的純空白序列 | 去空白後應等同沒有 token（未實測） |

- **目錄一定要經 `Policy::marks` 傳 `Mark::Dir`**：`mounts.rs:159` 對未登記的路徑預設 `Mark::Json`，會在 `~/.claude/agents` 建出 JSON 檔（D-426 同型）。
- 不可用 0 位元組當標記（使用者的空檔會被認成佔位而刪除）。
- `.vault-token` 不可用 `{}` 或註解（會被當成 token 送出）。

## commit 1：D-434

1. 新檔 `tool/sandbox/policy/home.rs`：上表前三列清單（一行一筆、字母序）與種類；`protected()` 只呼叫它。
2. 以 `ctx.home` 為基準無條件加入，不看是否存在，不依賴可寫根目錄是否就是家目錄（`allowWrite` 為家目錄上層時也要擋）。家目錄不可寫時 `mounts` 不建佔位。
3. 任何 `allowWrite` 都唯讀，明列該路徑也一樣（比照 D-429）。
4. `claude_md.rs` `load_layers`：內容等於佔位序列時略過，否則主機端並行會話會在 `/memory` 列出空白層。使用者自己的空檔行為不變。
5. 讀碼推定 `~/.ommd`、`~/.claude` 整個不存在時已被 `settings.json` 的上層佔位擋住；缺口在「上層存在、子目錄不存在」與 `allowWrite` 為家目錄上層。修正前就通過的案例列在 Reply。

## commit 2：D-437

1. D-433 的「不存在即唯讀佔位」擴到 `credentials.rs` `CATEGORIES`（約 14 行）全部位置，每筆能指定種類。D-433 已處理的位置（`.ssh`、ommd、Claude Code、`.moda/auth.json`）只加回歸斷言。
2. 已存在維持隱藏；信任來源的重新開放與可寫照 D-433；`preset` 與使用者 `denyRead` 行為不變。
3. 佔位不可被另一個命令當成「已存在的憑證」而改走 `Hidden`，否則先結束者刪掉佔位後，後者的掛載失效。D-433 若已處理就沿用，沒有則停下回報。

## 測試（`<wt>/oh-my-moda/crates/oh-my-moda-cli/tests/it/`，依字母序登記 `main.rs`）

`d434_home_config.rs`（`d434_`）、`d437_absent_credential_dirs.rs`（`d437_`）。各自先取得修正前失敗結果。

| 情境（`allowWrite ["~/"]`） | 對照（只差一個條件） |
|---|---|
| 不存在：`mkdir -p` 後建檔失敗，命令後不留東西 | 寫 `~/plain.txt` 成功 |
| 已存在：D-434 唯讀可讀；D-437 讀不到且不可寫 | 家目錄不可寫：沒有佔位 |
| D-434：`allowWrite` 為 HOME 上層仍擋 | 同設定寫 `~/plain.txt` 成功 |
| D-434：明列該路徑仍擋 | 明列 `~/plain.txt` 可寫 |
| D-437：使用者層明列可建立 | 專案層明列仍擋 |
| 命令執行中主機端寫入，結束後內容仍在 | 沒寫入的佔位清除 |
| 兩個命令重疊，先結束者不解除後者保護 | 單一命令 |
| 命令執行中主機端啟動 ommd：指示、keybindings、agents、skills 與沒有佔位時相同 | 使用者自建空 `AGENTS.md` 照舊載入 |

## 清除、限制、不做

- 沿用現行清除：最後持有者刪除；改過內容或目錄非空則保留；SIGKILL 殘留由下一個沙箱命令清除。
- 專案工作目錄不新增佔位。`cwd` 是家目錄時佔位會出現（必要；dotfiles repo 的 `git status` 會暫時看到）。
- 佔位期間主機端 `ln -s X ~/.claude/skills` 會建在目錄裡面、`ln -s` 到佔位檔回 File exists、「不存在才建立」的安裝程式會略過。寫入筆記。
- 不做：啟動檔（D-431、D-436）、`CATEGORIES` 以外的服務、`AWS_*`／`GNUPGHOME`／`AZURE_CONFIG_DIR` 改位置的環境變數、`AGENTS.md` 的 `@` 匯入目標、`~/.claude/workflows`。

## 步驟

- 隔離 HOME 與暫存目錄，先斷言目標在其內；不碰真實家目錄與憑證。
- commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`。
- 本機不跑 `cargo test`／`cargo build`；用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d434_`（與 `d437_`，項數大於 0），另跑 `d429_`、`d431_`、`d433_`。
- `<wt>/docs/usage.md` 補說明（標「v0.12.0 起，尚未出版」）；筆記 `<wt>/docs/notes/swe/D-434.md`、`D-437.md`。
- 不跑 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## 派工前確認（lead）

1. **D-433 可能有並行缺口（High，建議放行前先查；讀碼推定、未實測）：** `credentials::plan` 以是否存在決定掛載方式。命令 A 的佔位會讓命令 B 判為已存在而改走 `Hidden`，B 不持有該佔位的鎖；A 結束刪除後 B 的掛載失效，B 可能建立該檔。
2. **D-433 佔位與舊憑證庫：** `readable_store_path` 只看新檔是否存在；`~/.ommd/.credentials.json` 出現佔位時，只有舊檔 `~/.moda/auth.json` 的使用者主機端會暫時讀到 `{}`。確認 D-433 讀取端核對涵蓋。
3. `preset` 關閉時 `locations` 為空，建立保護可能一併消失，是否接受。
4. 明列該路徑仍唯讀（依 D-429）：現有明列 `~/.claude/skills`、`~/.ommd` 的使用者會變唯讀，需 pm 確認。
5. 排序取 D-429 → D-433 → D-431 → D-434＋437 → D-436。
6. `~/.claude/CLAUDE.md` 未列入（讀碼：使用者層只載入 `AGENTS.md`）。
7. CC 對明列放行、空白指示檔、`{}` keybindings 的行為：問 sa。

## Reply

### Lead 定案（2027-01-01）

1、2：併入 D-433 處理，本單沿用其結果。
3：不接受保護隨 `preset` 關閉而消失。`preset` 只控制讀取隱藏；建立保護一律生效。
4：（已由下方「更正」取代）
5：排序照單內。6：同意不列。7：由 lead 轉 sa，不擋派工，結果不同再改。

### PM 確認（2027-01-01）

（已由下方「更正」取代）

### 更正（PM 與 lead，2027-01-01；依 REQ-073 末節實測 `228e6712a`）

- CC 即使在 `allowWrite` 明列，也不解除保護。因此佔位表前三列的位置與 `~/.ommd` **一律唯讀，沒有放行方式**，與 commit 1 第 3 點、測試表「明列該路徑仍擋」一致。
- D-431 的啟動檔放行規則不變，不套用到這裡。
- `~/.claude/CLAUDE.md` 改為列入，補上定案第 6 點：CC 也保護它，不存在時不能建立。佔位沿用 `AGENTS.md` 的空白序列；ommd 使用者層不讀它，但主機上的 Claude Code 會讀，內容必須是空白。
- `keybindings.json` 的佔位改用 `{"bindings":[]}`，表格已改。
- `docs/usage.md` 寫明（標「v0.12.0 起，尚未出版」）：這些位置在沙箱內一律不能寫入或建立，`allowWrite` 明列也一樣；要修改請在沙箱外執行。

### lead 稽核（2027-01-01）

未派。等 D-429、D-433、D-431 合入。
