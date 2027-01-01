# 功能說明
`claude plugin`（別名 `claude plugins`）子命令提供完整的外掛（plugin）生命週期管理：安裝、更新、移除、啟用／停用、列舉、驗證、設定、建立 scaffold、市場（marketplace）管理，以及外掛自帶的測試與評估（eval）執行。與 `--plugin-dir`／`--plugin-url`（單次會話載入，見 REQ-044-plugin-dir、REQ-045-plugin-url）不同，`plugin` 子命令管理的是**持久安裝**的外掛。

# Claude Code 行為（來源）
基於 `claude plugin --help` 顯示的子命令（原文）：
- `configure <plugin>`：Show a plugin's options and which are unset, or save values from stdin with `--values-stdin`。
- `details <name>`：Show a plugin's component inventory and projected token cost。
- `disable [plugin]`：Disable an enabled plugin。
- `enable <plugin>`：Enable a disabled plugin。
- `eval [options] [target]`：Run eval cases（`<eval dir>/**/case.yaml` 或 `prompt.md` + `graders/*.md`）against a plugin；target 可以是路徑、外掛名稱或 `plugin@marketplace`；並附 no-plugin baseline arm；對不受信任的外掛目錄首次執行會先要求確認（`--trust-plugin` 可代答，用於 CI）。
- `init|new [options] <name>`：Scaffold a new plugin at `~/.claude/skills/<name>/`（下次會話自動以 `<name>@skills-dir` 載入）。
- `install|i [options] <plugin>`：Install a plugin from available marketplaces（可用 `plugin@marketplace` 指定來源市場）。
- `list [options]`：List installed plugins。
- `marketplace`：Manage Claude Code marketplaces。
- `prune|autoremove [options]`：Remove auto-installed dependencies that are no longer needed。
- `restore-set-aside [options] <plugin>`：把因組織宣告的 marketplace 取代另一來源而「擱置」的外掛，取回其 options 與 secrets。
- `tag [options] [path]`：Create a `{name}--v{version}` git tag for a plugin release，並驗證 plugin.json 與所在 marketplace 條目一致。
- `test [dir]`：Run a mod's tests。
- `uninstall|remove [options] <plugin>`：Uninstall an installed plugin。
- `update [options] <plugin>`：Update a plugin to the latest version（重新啟動後生效）。
- `validate [options] <path>`：Validate a plugin or marketplace manifest，或目錄中的 skills、agents、commands。

以上輸出即為本需求之行為來源{: .claude-help}。

## marketplace 用戶端（2026-12-23 補充）

文件：https://code.claude.com/docs/en/plugins/marketplace-reference 、/plugins/cli-reference 、/plugins/loading（2026-12-23 讀取）。實測：CC 2.1.356，隔離 HOME、無網路、本機 marketplace。

| 操作 | 結果 |
|---|---|
| `marketplace` 的子命令 | `add`、`list`、`remove`（`rm`）、`update`；沒有 `search`、`info` |
| `marketplace add <目錄>` 或 `<marketplace.json 路徑>` | exit 0；名稱取自 `marketplace.json` 的 `name`；寫入使用者設定的 `extraKnownMarketplaces` |
| 重複加入同一來源 | exit 0，說明已存在 |
| 同名但不同來源 | exit 0，改指向新來源，並說明原來源與新來源 |
| 路徑不存在、缺 `marketplace.json`、JSON 或結構錯誤、來源格式錯誤、git clone 失敗 | exit 1，說明原因，不註冊 |
| 名稱含空白或為保留字 `builtin` | exit 1，不註冊 |
| `install good@mk` | exit 0；`list` 顯示 `good@mk`、版本、實際讀取目錄、enabled |
| `install nope@mk` | exit 1：`Plugin "nope" not found in marketplace "mk". Your local copy may be out of date — try …marketplace update mk` |
| `install good@nomk` | exit 1：`… No marketplace by that name has been added. …` |
| `install nope` | exit 1：`Plugin "nope" not found in any configured marketplace.` |
| `install good`，兩個 marketplace 都有 | exit 0，安裝先加入者並顯示完整名稱 `good@aa`。先加入者的名稱字母序也在前，實際依據未證實 |
| 兩個 marketplace 的同名外掛都安裝 | 並存為 `good@aa`、`good@bb` |
| 條目 `source` 目錄不存在／不以 `./` 開頭 | exit 1，不註冊 |
| 版本 | `plugin.json` 的 `version` 優先於條目的 `version`；沒有 `plugin.json` 時以條目為 manifest |
| 本機目錄內指向外部的連結作為 `source` | 照常安裝 |
| `marketplace remove mk` | exit 0，同時移除由它安裝的外掛；不存在時 exit 1 |

文件補充：由本機路徑加入的 marketplace，相對路徑外掛直接從原目錄載入；其他情況複製到快取再載入。

# 使用者故事
作為開發者或團隊管理者，我希望以單一命令完成外掛的安裝、更新、停用、驗證與發佈檢查，使外掛的全生命週期可在 CI/CD 與日常終端中一致化執行，而不必手動管理 `~/.claude/skills` 目錄或 marketplace 來源。

# 功能需求 (FR)
- FR-063-01：`ommd plugin install <plugin>[@marketplace]` 必須能從可用 marketplace 安裝外掛；失敗時輸出可機器解析的錯誤並以非零退出碼結束。
- FR-063-02：`ommd plugin list` 必須列出已安裝外掛及其版本、啟用狀態與來源；支援機器可解析輸出（如 `--json`）。**PM 2027-01-01（SA-446）：** 欄位照 CC（ommd 有資料者）；不列內建項目、不含 `requiredByOrganization`；不加相依帶入標示（CC 實測沒有；取代原「第二批」）；第二批為 `--available`、`--data-size`；stdout 只有一份 JSON；registry 損壞時非零結束；不得輸出 `options`、`env`、headers，含帳密網址須遮罩。其餘未定項由 sa 實測 CC。
- FR-063-03：`ommd plugin enable <plugin>` / `ommd plugin disable [plugin]` 必須切換外掛啟用狀態，且對同一外掛為冪等操作。
- FR-063-04：`ommd plugin update <plugin>` 必須將外掛更新至最新版本，並提示需重新啟動後生效；`ommd plugin prune` 必須移除不再需要的自動安裝依賴。
- FR-063-05：`ommd plugin uninstall <plugin>`（別名 `remove`）必須完整移除外掛及其註冊資訊，以及外掛的資料目錄（`~/.ommd/plugins/data/<id>`）。**不得刪除 `~/.claude/skills/<plugin>`**：該目錄由 `plugin init` 建立，屬使用者自有技能內容；`plugin install` 不會寫入該目錄，uninstall 刪除會造成資料遺失。（PM 裁決 2026-12-29：與 Claude Code 行為對齊，Claude Code uninstall 僅移除外掛註冊，不碰 skills 目錄。）
- FR-063-06：`ommd plugin validate <path>` 必須驗證外掛或 marketplace 清單（以及目錄內的 skills、agents、commands），失敗時列出具體錯誤位置，退出碼非零。
  - 指定目錄時（D-264），先檢查 `.claude-plugin/` 下的 `plugin.json` 與 `marketplace.json`（兩者都有時都檢查），再檢查技能等元件。直接指定檔案時，對該檔套用相同的清單檢查。
  - 結果如下，錯誤與警告都指出檔案與欄位；語法錯誤另指出行與欄。

    | 內容 | ommd 的結果；除標明 ommd 自訂者外，與 CC 2.1.357 相同 |
    |---|---|
    | `plugin.json` 正確 | exit 0 |
    | JSON 語法錯誤 | 錯誤，exit 1 |
    | 欄位型別錯誤（例如 `"hooks": 5`）、缺 `name` | 錯誤，exit 1 |
    | `author` 是字串 | 錯誤，exit 1 |
    | `author` 是物件，但 `name` 缺少、不是字串或為空字串 | 錯誤（欄位寫 `author.name`），exit 1 |
    | `name` 含半形空白或控制字元 | 錯誤，exit 1 |
    | `homepage` 不能解析為絕對網址（`example.com`、空字串、`http://`） | 錯誤，exit 1；不限協定，`mailto:a@b.c` 可通過 |
    | 只有未知欄位 | 警告，exit 0；`--strict` 時 exit 1 |
    | 沒有 `plugin.json`，但有技能等元件 | 只檢查元件；元件沒有錯誤時 exit 0 |
    | 沒有清單，也沒有元件 | 錯誤，exit 1 |
    | `marketplace.json` 正確、`plugin.json` 語法錯誤 | 錯誤，exit 1 |
    | `.claude-plugin/plugin.json` 是失效的符號連結 | 錯誤，exit 1（**ommd 自訂**：清單讀不到就不應通過；CC 指定目錄時只警告、exit 0，`--strict` 時 exit 1） |
    | 沒有 `.claude-plugin/plugin.json`，但根目錄有 `plugin.json` | 對根目錄的檔案套用本表的欄位檢查，並警告 Claude Code 不讀這個位置，應移到 `.claude-plugin/plugin.json`。沒有其他錯誤時 exit 0，`--strict` 時 exit 1（**ommd 自訂**：ommd 載入時會讀這個位置；CC 不檢查也不提示） |

  - 補充規則（D-267）：
    - 一份清單有多項錯誤時全部列出。
    - `.claude-plugin/plugin.json` 存在時（包括失效的符號連結），不檢查根目錄的 `plugin.json`。
    - 直接指定根目錄的 `plugin.json` 時只檢查內容，不警告位置。
    - 新增的欄位錯誤只影響 `plugin validate`（以及 `init` 對名稱的檢查）。安裝、更新、啟用與載入維持原來的寬容規則，仍接受根目錄清單、字串 `author`、含空白的 `name` 與不是網址的 `homepage`。
    - 不做：CC 對 `外掛`、`Demo_X`、`a/b` 等不是 kebab-case 的名稱只警告，`repository`、`author.email`、`author.url` 則不檢查格式；ommd 對這些都不提示。

  - 不做 CC 的外掛目錄投稿檢查（README、LICENSE、圖示）；CC 的這些檢查也不影響預設的結束碼。
  - 實測輸出：`/home/ubuntu/Workspace/ommd-sandbox/pa/pleval/val-cc.out`（PM）、`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/d264/out.txt`（只有未知欄位、缺 `name`、兩種清單並存、空目錄、`--strict`）、`/home/ubuntu/Workspace/ommd-sandbox/pa/plval2/out.txt`（PM，D-267）、`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/d267/val.txt`（`author`、`name`、`homepage` 的邊界值，根目錄清單，失效連結）。
- FR-063-07：`ommd plugin details <name>` 必須顯示外掛的元件清單與預估 token 成本。
- FR-063-08：`ommd plugin init <name>` 必須在 `~/.claude/skills/<name>/` scaffold 新外掛，且下次會話可自動以 `<name>@skills-dir` 載入。`new` 是同一命令的別名，規則相同。
  - 檔案（D-267）：建立 `.claude-plugin/plugin.json` 與根目錄的 `SKILL.md`，不再建立根目錄的 `plugin.json`。指定 `--directory` 時，結構相同。
  - 清單內容：`name`、`version`（`0.1.0`）、`description`、`"skills": ["./"]`，以及依下列規則取得的 `author`。
  - 作者（同 CC，PM 裁決）：
    - 名稱取 `--author`；沒有指定時取 git 設定的 `user.name`。`email` 一律取 git 設定的 `user.email`，沒有時省略該欄。
    - git 設定以執行命令時的目錄為準，專案層優先於全域。
    - 有名稱時寫成 `"author": {"name": …, "email": …}`。沒有名稱時（只有 `user.email`、沒有 git 設定、找不到 git，或 `--author ""`）省略整個 `author`，不視為錯誤；不得填入 `Unknown`。
    - 輸出顯示實際寫入的名稱與 `email`；省略時說明沒有寫入作者（**ommd 自訂**：CC 不顯示寫入的值，只在省略時警告）。
    - `SKILL.md` 不寫作者。
  - 產物必須通過 `ommd plugin validate`（不加 `--strict`），`--description` 含冒號、引號、`#` 或換行時也一樣。現況以 `--description 'a: b'` 建立後，驗證會因 `SKILL.md` 的 frontmatter 語法錯誤而失敗。
  - 名稱為空，或含半形空白、控制字元時，exit 1，不建立任何檔案（同 CC）。否則產物通不過自己的驗證。
  - 名稱與覆寫（同 CC，PM 裁決納入 D-267）：
    - (a) 名稱含 `/`、`\`、`..`，或等於 `.` 時，exit 1，不建立任何檔案。現況 `init ../up` 會寫到技能目錄之外。
    - (b) 目標已有 `.claude-plugin/` 時，exit 1，不改動任何檔案，並提示改用 `--force`（`-f`）。沒有 `.claude-plugin/` 但已有 `SKILL.md` 時，保留原檔並說明。`--force` 時兩個檔案都覆寫。現況會直接覆寫使用者的 `SKILL.md`，沒有提示。
  - 不做：CC 的 `--author-email` 與 `--with`。
  - 實測輸出：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/d267/init.txt`（作者、重複執行、名稱）、`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/d267/git.txt`（作者與 git 設定的組合）、`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/d267/misc.txt`（特殊字元的說明文字、現行安裝基準）、`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/d267/force.txt`（`--force` 覆寫已修改的 `SKILL.md`）。

## marketplace 用戶端最小範圍（A 階段，SA-083 重做）

- FR-063-09（`marketplace add <source>`）：接受四種來源，其餘以明確訊息拒絕並列出支援格式：
  - (a) 目錄，內含 `.claude-plugin/marketplace.json`；
  - (b) `marketplace.json` 檔案路徑，根目錄為該檔往上兩層；
  - (c) `owner/repo`，可加 `@ref` 或 `#ref`；
  - (d) git 位址：`user@host:path`，或 CC 規則認定為 git 的 `http(s)://` 位址，可加 `#ref`。
- FR-063-10（驗證與註冊）：先取得並驗證 `marketplace.json`，全部通過才註冊；任何失敗都是 exit 1、說明原因、不留下設定或目錄。
  - `name`、`owner.name`、`plugins` 必填。marketplace 名稱與外掛名稱只能用英數字、`.`、`_`、`-`，以英數字開頭，不得含 `..`；`inline`、`builtin`、`skills-dir` 為保留字。
  - 註冊寫入 ommd 使用者設定 `~/.ommd/settings.json` 的 `extraKnownMarketplaces`，格式照 CC；保留檔案其他內容。不寫入 `~/.claude/settings.json`。
  - 同一來源重複加入 → exit 0；同名不同來源 → 改指向新來源，並印出新舊來源。
- FR-063-11（讀取範圍）：可用的 marketplace 為使用者層生效的 `extraKnownMarketplaces`。專案層與 local 層牽涉資料夾信任（REQ-293），A 階段忽略並警告一次；managed 層由 SA-164 處理。
- FR-063-12（`marketplace list`、`remove`）：`list` 列出名稱與來源，支援 `--json`；沒有時正常輸出、exit 0。`remove <name>`（別名 `rm`）移除註冊與 ommd 自己的 clone，並移除由它安裝的外掛及列出名稱；不得刪除使用者的本機 marketplace 目錄。不存在 → exit 1。
- FR-063-13（安裝）：`plugin install <name>@<marketplace>` 從該 marketplace 的條目取得外掛。
  - A 階段只支援相對路徑 `source`：必須以 `./` 開頭、不得含 `..`、目錄必須存在。物件型 `source`（`github`、`url`、`git-subdir`、`npm`、`archive`、`command`）→ exit 1，指出型別尚未支援。
  - 由 git 取得的 marketplace，`source` 解析符號連結後必須仍在 clone 目錄內，否則拒絕（**ommd 自訂**，CC 對本機目錄不檢查；本機目錄照 CC）。
  - 本機 marketplace 的外掛直接從原目錄載入；git marketplace 的外掛複製到 `~/.ommd/plugins/` 下的快取。沒有 `plugin.json` 的本機外掛相同，不改用複本（PM 2027-01-01，SA-083：架構設計第 7 節第 6 點不採用，照 CC）。
  - 版本依序取 `plugin.json`、條目的 `version`；都沒有時顯示 `unknown`。沒有 `plugin.json` 時以條目作為 manifest。
  - 安裝成功後 `plugin list` 顯示名稱、版本、來源 marketplace、enabled；下一個會話依 D-092 的路徑載入。重複安裝 → exit 0，說明已安裝。
- FR-063-14（單段名稱）：`plugin install <name>` 依加入順序查找所有 marketplace，取第一個符合者，輸出須顯示完整的 `name@marketplace`。
- FR-063-15（找不到）：`name@marketplace` 的 marketplace 未加入、其中沒有該外掛、或單段名稱都找不到時，exit 1，訊息分別指出是哪一種並附下一步命令；不得寫入登錄檔，`plugin list` 不出現該外掛。
- FR-063-16（同名外掛）：同名外掛已由其他來源安裝時，A 階段拒絕並指出現有來源，不得覆寫（**ommd 自訂、暫行**；CC 可並存，B 階段改為以 `name@marketplace` 識別）。
- FR-063-17（樁碼）：移除 `marketplace search`、`marketplace info`。CC 沒有這兩個命令，現行內容只印出說明文字，卻回傳成功。
- FR-063-18（單一檢查點）：加入來源、安裝、載入前都呼叫同一個來源檢查函式。A 階段一律放行；SA-164 在此實作政策，不必改動各命令。

### 分階段與分工

| 項目 | 範圍 |
|---|---|
| **A 階段：SA-083 重做** | FR-063-09～18 |
| B 階段：SA-324（派工前補 FR、AC） | `marketplace update`；`plugin update` 對 marketplace 外掛；條目來源 `github`、`url`、`git-subdir`；`install --marketplace`；`--scope project`／`local`（依 REQ-293）；同名並存 |
| C 階段：SA-325（低優先，派工前補 FR、AC） | `marketplace.json` 直接連結（`url`）；條目來源 `npm`、`archive`、`command`；`--sparse`；`strict: false` 與條目元件合併；自動更新（REQ-123） |
| SA-134（REQ-125） | 直接安裝 git 位址，不經 marketplace。A 階段共用它的 git 取得函式，不另寫一份 |
| D-093（已合入） | 單段名稱找不到時報錯。A 階段把它的查詢函式換成真正的查找 |
| SA-164（REQ-164） | managed 的允許與封鎖清單、受管註冊、鎖定。只使用 FR-063-18 的檢查點 |
| SA-304 | `/plugin` 互動選單，使用同一組函式 |

`owner/repo` 的歧義：`plugin install owner/repo` 是 REQ-125 的直接安裝；`marketplace add owner/repo` 是加入 marketplace，兩者不互相轉換。

# 非功能需求 (NFR)
- NFR-063-01：`list`／`details` 等查詢類子命令延遲不得超過 1 秒。
- NFR-063-02：`install`／`update`／`uninstall` 失敗時必須保證不遺留半完成狀態（或提供 `prune` 可復原）。
- NFR-063-03：`eval` 必須維持「不受信任外掛先確認」的預設行為；`--trust-plugin` 僅供 CI 明確指定。
- NFR-063-04：所有子命令的錯誤輸出必須為機器可解析格式（如 `Error: <code> <message>`）。
- NFR-063-05：marketplace 內容一律視為不可信資料。解析、列出與查找不得執行其中的任何命令；安裝時的外掛 `install` 命令沿用本機路徑安裝的既有規則，不得放寬。
- NFR-063-06：來源格式錯誤必須在發出網路請求前回報；錯誤訊息與 `list` 不得顯示網址中的帳號、密碼或權杖。

# 驗收條件（可測試）
- AC-063-01：執行 `ommd plugin list`，退出碼 0，輸出包含已安裝外掛清單（空清單亦須正常輸出而非報錯）。
- AC-063-02：執行 `ommd plugin install <測試用 marketplace 外掛>` 成功後，`ommd plugin list` 顯示該外掛為 enabled；執行 `ommd plugin disable <name>` 後狀態變為 disabled；`enable` 後復原。
- AC-063-03：對一個含語法錯誤的 marketplace.json 執行 `ommd plugin validate <path>`，輸出錯誤位置並以非零退出碼結束。
- AC-063-15（FR-063-06，D-264）：FR-063-06 表格的每一列以目錄執行一次；有 `plugin.json` 的各列另直接指定該檔執行一次 → 結束碼相同，訊息含檔案與欄位（語法錯誤含行與欄）。直接指定檔案時不檢查同目錄的 `marketplace.json`。
- AC-063-16（FR-063-06，D-267 欄位）：以 `.claude-plugin/plugin.json` 測試，指定目錄與直接指定檔案各一次：
  - exit 1 且訊息含檔案與欄位：`author` 為 `"a"`、`{}`、`{"name": ""}`、`{"name": 5}`；`name` 為 `my demo`、`a\tb`；`homepage` 為 `example.com`、空字串、`http://`。
  - exit 0：`author` 為 `{"name": "a"}`；沒有 `author`；`homepage` 為 `https://e.invalid/x`、`mailto:a@b.c`。
  - `name`、`author`、`homepage` 同時錯誤時，三項都列出。
- AC-063-17（FR-063-06，D-267 位置）：
  - 只有根目錄 `plugin.json` 且內容正確，元件分別為根目錄 `SKILL.md` 與 `skills/<名>/SKILL.md` → 都是 exit 0，並有位置警告；加 `--strict` → exit 1。
  - 根目錄 `plugin.json` 語法錯誤，或 `author` 為字串 → exit 1，訊息指出該檔，也有位置警告。
  - 兩處都有清單，只有根目錄的損壞 → exit 0，沒有位置警告。
  - `.claude-plugin/plugin.json` 是失效的符號連結 → exit 1；根目錄另有正確的 `plugin.json` 時結果相同。
- AC-063-18（FR-063-08，D-267 `init`）：在隔離 HOME 執行，git 設定只來自測試建立的檔案：
  - `init demo` → 只產生 `.claude-plugin/plugin.json` 與 `SKILL.md`；清單含 `"skills": ["./"]`；`SKILL.md` 沒有作者；兩個檔案都不含 `Unknown`。
  - `author` 的結果如下；輸出顯示的作者與清單一致，省略時有說明：

    | git 設定 | 參數 | 清單的 `author` |
    |---|---|---|
    | `user.name`＝`G`、`user.email`＝`g@example.invalid` | 無 | `{"name": "G", "email": "g@example.invalid"}` |
    | 同上 | `--author Me` | `{"name": "Me", "email": "g@example.invalid"}` |
    | 同上 | `--author ""` | 省略 |
    | 只有 `user.name`＝`G` | 無 | `{"name": "G"}` |
    | 只有 `user.email` | 無 | 省略 |
    | 沒有設定；另測 `PATH` 中沒有 git | 無 | 省略，exit 0 |
    | 沒有設定 | `--author Me` | `{"name": "Me"}` |
    | 全域與目前目錄的專案層都有設定 | 無 | 專案層的值 |

  - 上述產物，以及 `--description` 為 `a: b`、`say "hi" #x`、含換行的產物，以 `ommd plugin validate` 與 `claude plugin validate` 執行都是 exit 0（CC 部分由驗收人員並排執行，不列入自動測試）。
  - 下一個會話可使用技能 `demo`，且只出現一次；`plugin install <產物目錄>` 也成功。
  - `init "my demo"`、`init ""` → exit 1，沒有新檔案。`new` 與 `--directory` 各測一例，產物結構相同。
  - 名稱與覆寫：`init ../up`、`init a/b` → exit 1，沒有新檔案。重複執行 `init demo` → exit 1，兩個檔案逐位元組不變；加 `--force` → exit 0，以新內容覆寫。目錄只有內容為 `MINE` 的 `SKILL.md` 時 → exit 0，該檔不變，並產生清單。
- AC-063-19（既有外掛不受影響，D-267）：以下外掛的 `plugin install`、`plugin list`、停用後再啟用、新會話載入技能，結果與修改前相同：根目錄清單加字串 `author`（舊版 `init` 的產物）；`.claude-plugin/plugin.json` 加字串 `author`；`name` 為 `my demo`；`homepage` 為 `x`。修改前就已安裝的同樣外掛，升級後不必重裝即可載入。
- AC-063-04：執行 `ommd plugin init my-test-plugin` 後，目錄 `~/.claude/skills/my-test-plugin/` 存在且含合法 manifest，下次啟動可被識別。
- AC-063-05：`ommd plugin uninstall <name>` 完成後，`ommd plugin list` 不再列出該外掛，且其 skills 不再被載入。環境：隔離 HOME，本機路徑安裝外掛 `<name>`，預置 `~/.claude/skills/<name>/`（`SKILL.md` 與另一個自有檔案）與 `~/.ommd/plugins/data/<id>/`（放一個標記檔）。不帶旗標與帶 `--purge` 各執行一次，兩次都要成立：
  - `~/.claude/skills/<name>/` 的檔案清單與內容（逐檔雜湊）與執行前相同。
  - `~/.ommd/plugins/data/<id>` 不存在。
  - 對照：另一個外掛的資料目錄仍在。
- AC-063-06（加入本機 marketplace）：對含 `good`（`plugin.json` 1.2.3，附一個技能）的目錄 `mk` 執行 `marketplace add` → exit 0；`~/.ommd/settings.json` 出現該項且原有其他鍵不變；`~/.claude/settings.json` 不變；`marketplace list` 顯示 `mk`。改用 `marketplace.json` 路徑結果相同；重複執行 exit 0。
- AC-063-07（安裝）：接續上條，`plugin install good@mk` → exit 0；`plugin list` 顯示 `good`、`1.2.3`、`mk`、enabled；新會話載入該外掛的技能。以 `plugin install good` 測試結果相同，且輸出含 `good@mk`。
- AC-063-08（找不到）：`install nope@mk`、`install good@nomk`、`install nope` → 都是 exit 1、訊息可區分；登錄檔逐位元組不變。
- AC-063-09（加入失敗）：路徑不存在、缺檔、`{ bad`、缺 `name`、名稱含空白、名稱為 `builtin`、`not a source`、連不上的 git 位址 → 都是 exit 1；設定檔不變，沒有殘留目錄。
- AC-063-10（條目錯誤）：`source` 為 `./gone`、`../outside`、`{"source":"npm",…}` → 安裝該條目 exit 1，不登記該外掛；`marketplace add` 仍成功，同清單其他外掛可安裝（PM 2026-12-31，與 CC 相同）。git marketplace 內指向 clone 之外的符號連結也拒絕。
  - PM 2026-12-31：同名 marketplace 改指向新來源時，已安裝的外掛不自動切換，只提示重新安裝（安全例外：避免 hook 與 MCP 在未告知下被換掉；CC 立即切換）。含帳號密碼的網址拒絕，與 REQ-125 相同。
- AC-063-11（git marketplace）：以本機 HTTP git 伺服器提供 marketplace：`add`、`install`、`list`、新會話載入都成功；`#ref` 取得該分支的版本。伺服器關閉後，已安裝的外掛仍可載入。
- AC-063-12（同名）：`aa`、`bb` 都有 `good`，裝好 `good@aa` 後 `install good@bb` → exit 1，指出現有來源，登錄檔不變。
- AC-063-13（移除）：`marketplace remove mk` → exit 0，列出一併移除的 `good`，`plugin list` 不再顯示；使用者的 `mk` 目錄內容不變。`remove zz` → exit 1。
- AC-063-14：`marketplace search x` → 非零結束，顯示不認得的子命令。

# 相依
- REQ-125（SA-134，git 取得函式）、REQ-164（SA-164，來源政策）、REQ-293（專案層設定的信任）、D-092（已安裝外掛載入會話）、D-093（單段名稱）。
- 外掛清單與 marketplace 解析機制（與 `--plugin-dir`／`--plugin-url` 共用外掛載入路徑，見 REQ-044-plugin-dir、REQ-045-plugin-url）
- skills 目錄自動載入機制（`~/.claude/skills/`）
- 會話重啟機制（`update` 需重啟後生效）

# 建議里程碑
M2 — 外掛管理為生態系擴充能力，建議於技能/外掛基礎完成後實作

# 開放問題
- marketplace 的來源信任模型為何（https 憑證、簽章驗證）？
- `plugin eval` 的 eval runner 是否與 `plugin test` 共用實作？
- `restore-set-aside` 的觸發時機與 UI 呈現方式？
- `tag` 在 plugin.json 與 marketplace 條目不一致時的錯誤訊息格式？

# 變更紀錄
- 2026-12-31：AC-063-05 補可驗證條件：`--purge` 與否，skills 目錄不變、資料目錄已刪除（lead 指示）。
- 2026-12-24：FR-063-06 補 `author`、`name`、`homepage`、失效連結與根目錄清單的規則，FR-063-08 改寫 `init` 的產物，新增 AC-063-16～19（D-267，PM 指示）。PM 同日採用（0c9f306ea），並裁決：`author` 改為照 CC 取 git 設定；FR-063-08 的 (a)、(b) 納入 D-267；`author.name` 缺少或為空時 exit 1。
- 2026-12-24：FR-063-06 補上指定目錄時的清單檢查，新增 AC-063-15（D-264，PM 指示）。
- 2026-12-23：依 PM 派工（/home/ubuntu/Workspace/oh-my-moda/handoff/V080-spec-clarify-sa.md 第 9 項）定出 marketplace 用戶端最小範圍：新增 FR-063-09～18、NFR-063-05～06、AC-063-06～14、分階段與分工表、CC 2.1.356 實測。PM 同日採用（bbe03d1bb），A／B／C 拆法與自訂項目全部核准。
- 2026-12-29：FR-063-05 與 AC-063-05 補充 PM 裁決：plugin uninstall 不得刪除 `~/.claude/skills/<plugin>`，僅移除外掛註冊與資料目錄（`~/.ommd/plugins/data/<id>`），避免刪除使用者自有技能造成資料遺失；與 Claude Code 行為對齊（Claude Code uninstall 僅移除外掛註冊，不碰 skills 目錄）。

## CC 2.1.358 實測：`plugin list --json`（sa 2027-01-01，SA-446，`docs/architecture/SA-144/`）

| 來源／情境 | 輸出 |
|---|---|
| 一般欄位 | `id`、`version`、`scope`、`enabled`、`installPath`、`installedAt`、`lastUpdated`、`projectEnabled` |
| 本機資料夾 marketplace | 另有 `readFromFolder`、`folderVersion` |
| `project`／`local` scope | 另有 `projectPath`；`projectEnabled` 在 `local` 為 false |
| git 來源 | 只有一般欄位 |
| `.claude/skills/<名>` | `id: <名>@skills-dir`，沒有時間欄位 |
| `--plugin-dir` | `id: <名>@inline`、`scope: session` |
| `--plugin-dir` 路徑不存在 | `id: inline[0]`、`enabled: false`、`errors`、`errorDetails`，結束碼 0 |
| 停用 | `enabled: false`，仍列出 |
| 自動帶入的相依 | **沒有任何標示欄位** |
| `--available` | 頂層改為 `{"installed": […], "available": [{pluginId,name,description,marketplaceName,source}]}`；須搭配 `--json`，不帶時輸出不變 |
| `--data-size` | 有資料目錄者加 `dataDirSize: {bytes, human}` |
| `--verbose` | 沒有此旗標，結束碼 1 |
| 壞欄位（SA-148） | `notes`（文字）、`noteDetails: [{type: "manifest-field-ignored", plugin}]` |
| 安裝後 manifest 壞掉 | 該項 `errors`、`errorDetails[type=manifest-parse-error]`，缺 `folderVersion`；其他照列；結束碼 0 |
| 來源資料夾消失 | 該項 `errors`（`Plugin directory not found…`），結束碼 0 |
| 無外掛 | `[]`（CC 另列內建項目） |
| `installed_plugins.json` 損壞 | `[]`、結束碼 0、檔案不改寫。ommd 依 FR-063-02 非零結束，刻意不同 |

## CC 2.1.358：`install name@marketplace --version`（sa 2027-01-01，SA-083）

`claude plugin install x@y --version 1.0.0` → `error: unknown option '--version'`；`install --help` 無版本旗標。版本由 marketplace 清單決定。

**PM 裁決（2027-01-01，lead 同意）：** `name@marketplace` 形式帶 `--version` → 非零結束、不安裝、不改寫任何檔案，訊息說明版本由 marketplace 決定。其他來源的 `--version` 維持現狀。

