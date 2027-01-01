**Task ID:** SA-144
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** Medium，安全（相依外掛帶入 hook／MCP）
**狀態：暫不可派**，前置見下
**前置：** SA-140、D-418。（2027-01-01 更正：檔尾「前置已滿足，可派」有誤。）
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-144-swe-<n>`（`<wt>`，分支 `SA-144-swe-<n>`，從 main 建）

# 外掛 `optionalDependencies`：隨主外掛安裝，可個別停用／解除安裝

## 依據與現況

- REQ-135；文末兩節「CC 2.1.358 實測」與 PM 裁決（2027-01-01）優先於前文。FR-135-06 已撤回。
- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md`「SA-140／144／145 改寫版」。實測輸出：`<wt>/oh-my-moda/docs/architecture/SA-140/`。
- 未實作：`crates/` 無 `optionalDependencies`；`agent/plugin/manifest.rs` `FIELDS` 只有 `dependencies`。未見 SA-144 分支。
- ommd 尚無 marketplace 安裝：`marketplace.rs` 只有 search／info 樣板，`known_marketplace.rs` 只查名稱。

## 前置

1. SA-083（083a；git 來源案例另需 083c）合入。設計：`<wt>/oh-my-moda/docs/architecture/SA-083/design.md`。
2. SA-140（版本閘控）合入。
3. SA-384（`SA-384-swe-20262788`，改 `loading.rs`）、D-418（改 `install.rs`、移除 install 命令執行）未合入。
4. PR #1117 已合入（`935fd1ead`），解除安裝前置已滿足。

## 行為

| 情形 | 結果 |
|---|---|
| 元素為字串或 `{"name":…,"version":…}` | 安裝並啟用，`(+ N optional dependency: …)` |
| 整欄非陣列 | 載入時忽略、主外掛照裝、exit 0；`validate` 只警告（`must be a list of plugin names … ignored at load time`）、exit 0 |
| 陣列含非字串、非法名稱 | 逐項警告 `optionalDependencies[i]`、略過該項，其餘照裝 |
| 相依還有相依 | 遞移安裝 |
| 找不到／git 來源版本不相容 | 主外掛照裝、exit 0，逐項 `left out: <名>（原因）` |
| 本地資料夾來源版本不相容 | 照裝並附 Note |
| 跨 marketplace | 主外掛的 marketplace 有列 `allowCrossMarketplaceDependenciesOn` 才裝；否則 `left out … does not allow, install it by name` |
| 相依 `defaultEnabled: false` | 安裝但停用：`(off by default)` |
| `install` 已安裝的主外掛 | 補上尚缺的相依 |
| `update`／`enable`，manifest 新增相依 | **帶入新相依**（跨 marketplace 限制照舊） |
| 曾解除或停用的相依 | 不帶回：`left out: <名> (uninstalled or turned off earlier, install it by name to get it back)` |
| 同名異來源 | FR-063-16 仍在時列 `left out` 並說明原因 |
| `--plugin-dir` | 不安裝相依 |
| `--json` | `left out` 放在 stdout 那一行的 `message` 內 |
| `disable`／`uninstall` 相依 | 只影響該相依 |
| 解除主外掛 | 相依保留，提示 `N auto-installed dependencies no longer needed: …` 與 `plugin prune` |
| `prune` | 非 TTY：列清單、提示加 `-y`、不刪、exit 0；TTY：`Remove? [y/N]`；刪除時一併刪資料目錄；旗標 `--dry-run`、`-s/--scope`（預設 user）、`-y`，別名 `autoremove` |
| 相依已停用、或主外掛停用 | 仍算需要，不列入 `prune` |
| `list`（文字與 JSON） | **不標示**自動帶入；只在登錄檔記 `auto: true` |

必要相依 `dependencies` 屬 SA-442，不做。

## 安全（manifest 與 marketplace 一律不可信）

- 只從已登錄的 marketplace 解析：預設限主外掛的 marketplace；`名@其他市集` 須在主外掛 marketplace 的 `allowCrossMarketplaceDependenciesOn`。相依名稱拒絕 git 位址、網址、路徑。允許清單只讀已登錄 marketplace 的清單檔，不讀外掛 manifest。
- 名稱先過 `valid_name` 才可組路徑；條目 `source` 與連結沿用 083 的 `copy_tree` 與範圍檢查。
- 每個相依各自呼叫 `check_source` 與 SA-140 閘控。相依的 `install` 命令不得執行。
- `update`／`enable` 帶入的新相依等同安裝：同樣過上述檢查與告知。
- 每個含 hook 的相依各自告知（`hook_notice`），沒告知不得寫 `hooks_notified: true`；MCP 沿用 SA-384 首次告知。
- 同名同來源已存在：保留原紀錄，不改啟用、版本與 `auto`。
- 已訪集合防循環；上限深度 8、總數 32，超出列入 `left out`。輸出經 `printable`。

## 改法

- 新檔 `cli/commands/plugin/install/optional_deps.rs`（解析、走訪、結果），`install`、`update`、`enable` 共用；各入口只加一個呼叫。`install::run` 約 95 行（上限 100）。
- `InstalledPlugin` 加 `auto`、`optional_deps`（`serde(default)`，舊紀錄可讀）。prune 依紀錄判斷，不重讀 manifest。
- 解除或停用過的自動相依名稱記在登錄檔（使用者以名稱安裝時清除）；主外掛解除後仍保留（CC 未測，取不帶回）。
- 主外掛與相依一次 `save_registry`；失敗回滾已放入的目錄。
- `FIELDS` 依字母序加 `optionalDependencies`；`validate` 加上述警告。`uninstall` 印提示。`list` 不改。
- `prune.rs`：只移除 `auto` 且無人列出者；沒有時維持「沒有可移除的項目」開頭，刪掉「ommd 不會自動安裝」。補齊表列旗標中缺的項目。資料目錄清理沿用 `uninstall.rs` 與 `kept_ids`。
- 行數：`install.rs` 411、`state.rs` 131、`uninstall.rs` 63，皆不在 module-baseline；開工時重核。

## 測試（先寫，確認修正前失敗）

`cli/tests/it/sa144_optional_deps.rs`（依字母序登記），沿用 SA-083 測試設施；以登錄檔與 stub 請求判定。

| `sa144_` 案例 | 對照（只改一項） |
|---|---|
| `p→q` 安裝兩者、登錄檔 `q` 記 `auto: true`、`list` 無標示 | 移除欄位：只有 `p` |
| `p→q→r`；`p↔q` 循環可結束 | `q` 無相依 |
| 缺少的名稱：`left out`、exit 0 | 名稱存在 |
| 路徑、網址、`../x`、非字串元素：不裝、其餘照裝 | 合法名稱 |
| 整欄字串：只裝 `p`、exit 0；`validate` 警告、exit 0 | 改為陣列 |
| 跨市集未在允許清單：`left out` | 列入清單：安裝 |
| git 來源不相容：略過 | 範圍相容 |
| 第 33 個、深度 9：略過 | 32、8 |
| 既有手動安裝且停用的 `q` 不變 | 原本沒有 `q` |
| `defaultEnabled: false`：停用 | 拿掉該欄：啟用 |
| 解除 `q` 後再 `install p`：不帶回 | 未解除、僅缺紀錄的新相依：補上 |
| 停用 `q` 後 `update p`：維持停用 | 未停用：啟用狀態不變 |
| `update`／`enable` 後新增的相依被帶入 | manifest 未新增 |
| 同名異來源：`left out` | 同來源：沿用既有紀錄 |
| 相依含 hook（安裝與 `update` 各一）：有告知 | 無 hook |
| `--plugin-dir p`：不裝相依 | `install p` |
| `install --json`：`left out` 在 `message` | 無缺項：`message` 不含 |
| `disable q`／`uninstall q` 後 `p` 仍載入 | 不執行該命令 |
| `uninstall p` 有提示、`prune -y` 移除 `q` 與資料目錄 | `q` 手動安裝：無提示、不移除 |
| `prune` 非 TTY 無 `-y`：不刪；TTY 答 `n`：不刪 | 加 `-y`；答 `y` |
| 停用的 `q`、停用的 `p`：`prune` 不列 | 解除 `p`：列出 `q` |

政策擋下相依的案例：083a 階段寫不出來就延到 `check_source` 有拒絕邏輯的那一張，不寫假案例。

`d263_plugin_placeholders` 與 `tests/acceptance/D-263.sh` 只比對「沒有可移除的項目」，前提仍成立。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-144:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa144_`（項數大於 0），另跑 `d263_`、`sa083_`、`sa140_`。隔離 HOME、本機 stub、假金鑰。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 文件：`<wt>/docs/usage.md`（含 `plugin prune` 段）、`<wt>/docs/notes/swe/SA-144.md`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## 未實測（問 sa，取安全預設）

- URL、本機路徑、git 位址直接安裝時的相依：不安裝。
- `enable` 在 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` 下 CC 明說未檢查相依：ommd 是否比照。
- 主外掛解除後重裝，曾解除的相依是否仍不帶回。

## Reply

### Lead（2027-01-01 09:20）

前置已滿足，可派；未派原因只有 swe 名額（4/4）。空出後由 triage 排入。

### Lead 與 PM 定案（2027-01-01）

- lead：深度 8、總數 32 採用。政策案例若 083a 階段寫不出來，延到 `check_source` 有拒絕邏輯的那一張，不寫假的案例。
- PM：格式錯誤時整欄忽略（FR-135-04、AC-135-05 已改）；`list --json` 另登 SA-446，AC-135-06 改為 `list` 可查；`prune` 實際移除相依，FR-331-20 已註明由 REQ-135 取代。

### PM 定案（2027-01-01，REQ-135 末節實測）：取代本單的預設

- `update`／`enable` 會**帶入新宣告的相依**，取代「只提示」；跨 marketplace 限制照舊。曾解除的相依不帶回，列為 `left out`。
- `list` 不標示自動帶入（撤 FR-135-06），只在紀錄寫 `auto: true`。
- `prune`：非 TTY 須 `-y`，TTY 問 `[y/N]`，一併刪除資料目錄；停用中的相依仍算需要。
- `validate`、`defaultEnabled: false`、`--plugin-dir`、同名異來源：照 REQ-135 末節。

### lead 稽核（2027-01-01）

未派。裁決已定，swe 名額空出後依本單前置派工。
