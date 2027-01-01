# D-436（Low，安全）：D-431 未涵蓋的啟動類檔與目錄

- **Task ID**：D-436　**From**：lead（triage 擬稿）　**執行者**：swe-<n>
- **前置**：D-431 合入 main（沿用 `policy/startup.rs`）。建議排在 D-434 之後（都改 `placeholder.rs`）。
- **Worktree**（`<wt>`）：`/home/ubuntu/Workspace/oh-my-moda-wt/D-436-swe-<n>`

## 路徑與佔位（`<h>`＝HOME）

| 路徑 | 種類 | 佔位期間主機端看到 |
|---|---|---|
| `<h>/.bash_aliases`、`.bash_logout`、`.zlogout` | 檔案，D-431 的註解佔位 | 被 source 時沒有任何動作 |
| `<h>/.config/fish/conf.d`、`functions` | 空目錄（`Mark::Dir`） | fish 沒有可載入項目（未實測） |

## 做法（路徑根 `<wt>/oh-my-moda/crates/oh-my-moda-agent/src/tool/sandbox/`）

1. `policy/startup.rs`：清單加上列 5 筆（字母序），每筆標明檔案或目錄。
2. 目錄經 `Policy::marks` 傳 `Mark::Dir`，否則會建出註解檔或 JSON 檔。
3. 其餘同 D-431：只限家目錄且在可寫範圍內；不存在也保護；`cwd` 是家目錄時也套用。
4. 放行同 D-431：信任來源的 `allowWrite` 解析後等於該項目。明列目錄即放行整個目錄；只明列目錄內某檔不放行。`denyWrite` 優先。
5. `placeholder.rs` 不新增種類。

## 必過測試（`<wt>/oh-my-moda/crates/oh-my-moda-cli/tests/it/d436_shell_extras.rs`，依字母序登記，前綴 `d436_`）

| 情境（`allowWrite ["~/"]`） | 對照（只差一個條件） |
|---|---|
| 3 個檔既有：覆寫、改名覆蓋、搬走、刪除皆失敗 | 同操作對 `~/plain.txt` 成功 |
| 5 項不存在：建立失敗，命令後不存在 | 建立 `~/plain.txt` 成功 |
| 目錄既有：內部新增 `x.fish` 失敗 | `.config/fish/other/x.fish` 成功 |
| `.config/fish` 不存在：`mkdir -p` 後寫入失敗 | 家目錄不可寫：沒有佔位 |
| 使用者層明列該項目可寫 | 專案層明列仍唯讀 |
| 專案目錄同名項目可建立 | 家目錄同名項目擋下 |
| 命令執行中主機端 `bash -l` 後登出：結束碼 0、無錯誤 | 沒有沙箱命令時相同 |

先取得修正前失敗結果，重現不了就停下回報。

## 清除與限制

- 沿用現行清除；使用者改過內容或目錄非空則保留。不在專案工作目錄新增佔位。
- 佔位期間「不存在才建立」的安裝程式會略過或改成追加。
- 不做：被啟動檔 source 的其他檔、`$ZDOTDIR`、`$XDG_CONFIG_HOME`、`$BASH_ENV`、fish `completions`。
- fish 對空 `conf.d`／`functions` 的行為、CC 對這 5 項的行為：問 sa。

## 步驟

- 隔離 HOME，不碰真實家目錄。
- commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`。
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d436_`（項數大於 0），另跑 `d431_`。本機不跑 `cargo test`／`cargo build`。
- `<wt>/docs/usage.md` 補清單（標「v0.12.0 起，尚未出版」）；筆記 `<wt>/docs/notes/swe/D-436.md`。
- commit 訊息 `D-436:`。不跑 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。結果寫在 `## Reply` 之後（`###` 標題），通知 lead。

## Reply

### lead 稽核（2027-01-01）

未派。等 D-431 合入，排在 D-434 之後。
