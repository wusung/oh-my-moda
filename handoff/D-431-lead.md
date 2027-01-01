# D-431（Medium，安全）：`allowWrite` 含家目錄時，沙箱命令可改或建立 shell 啟動檔

- **Task ID**：D-431
- **From**：lead（triage 擬稿）　**執行者**：swe-<n>
- **前置**：D-429、D-433 都合入 main（三單共用 `protected()`／`Policy::new` 與 `placeholder.rs`），再從 main 分出。開工先重讀合入後的 `Mark`、`MARKS` 與 `Policy::new`。
- **Worktree**（`<wt>`）：`/home/ubuntu/Workspace/oh-my-moda-wt/D-431-swe-<n>`，分支 `D-431-swe-<n>`

## 問題（部署版 `gfe8bb5a39` 於隔離 HOME、`allowWrite ["~/"]` 已重現）

| 檔案 | 既有 | 不存在 |
|---|---|---|
| `.bashrc`、`.bash_profile`、`.profile`、`.zshrc`、`.zprofile` | 唯讀（覆寫、改名、刪除擋下，只測 `.bashrc` 的改名／刪除） | **可建立** |
| `.zshenv`、`.zlogin`、`.bash_login`、`.config/fish/config.fish` | **可改** | **可建立**（`~/.config` 也不存在時 fish 被附帶擋下） |

- `allowWrite` 明列既有 `.bashrc` 仍唯讀（本單改為放行）。
- 預設設定下家目錄不可寫，不受影響。
- 證據：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/architecture/D-431/`（未 commit）。

## 做法

1. 新檔 `tool/sandbox/policy/startup.rs`：9 個檔的清單（一行一筆、字母序，各附佔位種類）與判斷；單元測試放 `policy/startup/tests.rs`。
2. **不放在 `protected()` 內**（其中路徑未解析，`writable` 已解析）。在 `Policy::new` 的 `resolve_protected` 之後、`read_only.extend(protected_ro)` 之前呼叫一次：逐檔 `resolved(home/<名>)`，解析結果位於某個 `writable` 之下才處理；不論是否存在都加入 `protected_ro` 與 `marks`。`Policy::new` 上限 100 行（main 已 98 行），呼叫處超限時把相鄰邏輯抽成函式。
3. 專案等其他根目錄的 `EXISTING` 行為不變，不新增佔位。`cwd` 或附加目錄就是家目錄時適用第 2 點。
4. 放行須同時成立：`settings.trusted.allow_write`（使用者、`--settings`、managed）某項經 `normalize_path` 後等於 `home/<名>`；解析後的路徑在 `listed.open` 內（經符號連結者不放行）。
   - 放行只從 `protected_ro` 移除該路徑（含 `EXISTING` 產生的），`marks` 照常登記；不動 `deny_write`。這樣同時列於 `denyWrite` 且檔案不存在時仍用啟動檔佔位，不落到 JSON 佔位。
   - `Context` 新增 `trusted_allow_write: &[String]`，更新 `bwrap.rs` 兩處（約 92、145）與 `policy/tests.rs`、`policy/listed/tests.rs` 的建構處。
   - 目錄涵蓋、附加目錄、專案層與 local 層設定不算。
5. 佔位（`placeholder.rs` 新增種類，經 `Policy::marks` 傳入）：
   - 不可用 JSON 佔位（bash 會報 `{}: command not found`）；目錄佔位會報 `is a directory`。
   - `.bash_profile`、`.bash_login` 不可只放空檔或註解：bash login shell 會因此跳過 `~/.profile`（實測）。
   - `/dev/null` 只蓋沙箱內，主機仍會產生掛載點檔案。
   - `.bash_profile`：標記註解行＋`if [ -r ~/.bash_login ];then . ~/.bash_login;elif [ -r ~/.profile ];then . ~/.profile;fi`（新種類 `Mark::BashProfile`）
   - `.bash_login`：標記註解行＋`if [ -r ~/.profile ];then . ~/.profile;fi`（新種類 `Mark::BashLogin`）
   - 其餘 7 檔沿用 `Mark::GitComment`（內容即 `# ommd sandbox placeholder (safe to delete)`），更新其說明註解。
   - `MAX_MARK` 64 → 256，兩個新內容加入 `MARKS`（保留 D-433 的項目）；非 `Mark::Json`，沙箱內以自身唯讀掛載。
   - `~/.config`、`~/.config/fish` 不存在時，佔位的是最上層缺少的目錄（`Mark::Dir`），命令執行期間其中不能寫。
6. 清除沿用現行機制：最後一個持有者刪除；使用者改過內容則保留。`ommd` 被 SIGKILL 時佔位留下，下一個沙箱命令認出並清除（以 JSON 佔位實測）。佔位長期留著也必須無害。

## 必過測試

`<wt>/oh-my-moda/crates/oh-my-moda-cli/tests/it/d431_shell_startup.rs`，依字母序登記 `main.rs`，前綴 `d431_`。先取得修正前的失敗結果。隔離 HOME、沙箱啟用，寫入放在專案內腳本，確認 `bwrap` 有執行。

| 情境（`allowWrite` 含 `~/`） | 斷言 |
|---|---|
| 9 個檔既有：覆寫、改名覆蓋、搬走、刪除 | 失敗，內容不變 |
| 9 個檔不存在：建立 | 失敗，命令後不存在 |
| `~/.config`、`~/.config/fish` 分別不存在／存在 | 同上，不留新目錄 |
| 對照 `~/plain.txt` | 成功 |
| 使用者層明列該檔（既有、不存在） | 可寫；其他啟動檔仍唯讀 |
| 只明列上層目錄；專案層明列該檔 | 仍唯讀 |
| 同時列於 `denyWrite` | 唯讀 |
| 專案目錄同名檔不存在 | 可建立，專案不多出佔位 |
| 家目錄不可寫 | 家目錄無任何啟動檔佔位 |
| 命令執行中主機端開 `bash -l`（只有 `~/.profile`） | `.profile` 有執行、無錯誤 |
| 殘留佔位＋下一個沙箱命令 | 佔位清除 |
| 佔位被使用者追加內容 | 保留 |
| 只明列該檔（家目錄其他處不可寫），專案層 | 唯讀（現行可寫，屬行為改變） |
| 啟動檔是指向可寫範圍內的符號連結，且明列該連結 | 目標仍唯讀 |
| 同時列於 `allowWrite`、`denyWrite` 且不存在 | 建立失敗，結束後不存在 |
| 兩個沙箱命令重疊，先啟動者先結束 | 後者仍不能建立，結束後無殘留 |

## 步驟與限制

- 不碰真實家目錄，不改 sysctl、AppArmor。
- commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`D-431:`，只加明確檔案）。
- 本機不跑 `cargo test`、`cargo build`；用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli <前綴>` 依序跑 `d431_`、`d429_`、`d433_`、`sa340_`、`sa353_`，再跑 `quick_test.py test oh-my-moda-agent sandbox::`；每次項數大於 0。
- `<wt>/docs/usage.md` 補保護清單、放行方式、佔位行為（標「v0.12.0 起，尚未出版」）；做法與限制記 `<wt>/docs/notes/swe/D-431.md`。不改 changelog。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## 已知限制（寫入筆記）

- 不含 `.bash_logout`、`.zlogout`、`.bash_aliases`、fish `conf.d`／`functions`、被啟動檔 source 的檔、`$ZDOTDIR`、`$XDG_CONFIG_HOME`、`$BASH_ENV`。
- 佔位存在期間 zsh 首次設定精靈不出現；「不存在才建立」的安裝程式會改為追加到佔位檔。
- 異常結束的殘留在家目錄不再可寫後不會自動清除；舊版 `ommd` 不認得超過 64 位元組的佔位。
- fish 未安裝，佔位行為未實測。
- 只處理 `HOME`，不含設定改寫後的命令 `HOME`（D-145）。
- 啟動檔是符號連結時保護的是目標；連結本身依現行連結登記規則處理。

## 派工前確認

已定案，見 Reply。

## Reply

### Lead 定案（2027-01-01）

1. 放行只認使用者層、`--settings`、managed，且路徑等於該檔（PM 已採用）。
2. `.bash_logout`、`.zlogout`、`.bash_aliases`、fish `conf.d` 另案 D-436。
3. 工作目錄就是家目錄時也套用。
4. 佔位方式採用單內寫法。只保護既有檔會留下「先建立再於沙箱外執行」的缺口，不採用。佔位只在家目錄可寫時出現。
5. 前置改為 D-429 與 D-433 都合入：三單共用 `protected()` 與 `placeholder.rs`。

### triage 前置核對（2027-01-01，main `b4c03ad05`）

- D-429 `b3110c3c0`、D-433 `56aa4fdab` 皆未合入；D-433 產品碼尚未 commit、仍在變動，合入後須重核。
- 原單兩項假設不成立，已改：判斷不能放 `protected()`（路徑未解析）；`Context` 沒有信任來源的 `allowWrite`，需加欄位。
- 請 lead 留意：專案層只明列某啟動檔（家目錄其他處不可寫）時，現行可寫、本單改為唯讀；該檔不存在時會出現佔位。這與定案第 4 點「佔位只在家目錄可寫時出現」略有出入，取保護。

### lead 稽核（2027-01-01）

裁決：上一段取保護，確認。未派，等 D-429（PR #1172）、D-433 合入。
