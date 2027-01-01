**Task ID:** SA-083（083a：本機 marketplace 端到端）
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** Medium（含安全條件）
**狀態：暫不派。** 前置：D-312、SA-384 PR-A（#1158）、D-366、D-418（#1153）、D-375 合入（同改 `install.rs`／`state.rs`／設定寫入）。SA-063 已合入（`935fd1ead`）。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-<n>`（`<wt>`，分支 `SA-083-swe-<n>`，從 main 建）

# `marketplace add`／`list`，以及從本機 marketplace 實際安裝

## 依據

REQ-063 FR-063-09(a)(b)、10～18、NFR-063-05～06；AC-063-06～08、09 與 10（本機）、12、14。
設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-083/design.md` 第 3、5、6 節（下列修正優先）。
不在本單：`remove`（083b）、git 來源（083c，本單回「尚未支援」exit 1）、B／C 階段、`pluginRedirects`。

## 現況（讀碼；路徑省略 `<wt>/oh-my-moda/crates/oh-my-moda-`）

- `cli/src/commands/plugin/marketplace.rs`、`args/marketplace.rs`：只有 `search`、`info` 樁碼。
- `install.rs`（約 99-112）：`name@任意名稱` 只登記名稱、exit 0；約 204 以裸名覆蓋；約 385-397 無 `@` 填 `default`。
- `install/known_marketplace.rs`：只供單段名稱查找（本單刪除）。
- `state.rs`（約 8-26）無 marketplace 欄；`session_plugins.rs` → `agent/src/plugin/loading.rs`（約 117）。
- `validate/manifests.rs`：`marketplace.json` 只檢查語法。

## 做法（依序 commit，`SA-083:`）

1. `InstalledPlugin.marketplace: Option<Origin>`、`id()`、`data_id()`；`load_installed_plugin` 分開傳 name 與 data_id；`uninstall.rs` 的資料目錄與 `kept_ids` 一併改用。行為不變。
2. 新檔 `config/src/marketplace.rs`、`settings/user_file.rs`、`cli/.../marketplace/{add,list,store,manifest}.rs`；移除 `search`、`info`；`validate` 共用解析。`list --json` 欄位照 CC：`name`、`source`、`path`、`installLocation`。
3. 新檔 `install/from_marketplace.rs`、`copy_tree.rs`；`install::run` 已近 100 行，只加呼叫。
4. 測試與文件。

## 對設計的修正

- 設定寫入**不可**照設計 3.4 的暫存檔改名（改名寫入受保護設定檔會使沙箱唯讀保護失效）：用 D-375 合入後的原地寫入函式。
- D-418 合入後安裝不再執行 `install` 命令，marketplace 路徑不得加回；設計 T7「install 後標記存在」作廢。
- D-312 的改名邏輯不套用於 marketplace 安裝，登錄名稱用條目名稱。
- SA-050 若先合入：`marketplace add` 在受限模式拒絕寫入；讀註冊走 `candidate_settings_paths()`。

## 安全

- 名稱規則先於任何 `join`；`source` 須 `./` 開頭、無 `..`。
- 複製只收一般檔、目錄、解析後仍在外掛內的相對連結。
- 不寫 `~/.claude/settings.json`；設定壞檔時逐位元組不變；設定檔是連結用 `link_registry::resolve`。
- `check_source` 在 add、install、load 三處呼叫，各記一行 debug log。
- 含帳密的來源不出現在任何輸出與設定檔。
- 重新指向新來源時已安裝外掛不自動切換，只提示。
- 沿用既有 hook 告知（SA-348）與 SA-384 的 MCP 首次告知。

## 測試（先寫，確認修正前失敗）

`cli/tests/it/sa083_marketplace_local.rs`（前綴 `sa083_`，依字母序登記），隔離 HOME、127.0.0.1 stub、假金鑰。

| 反例 | 對照（只差一個條件） |
|---|---|
| `install nope@mk`／`good@nomk`／`nope`：exit 1、訊息可區分、登錄檔不變 | `good@mk`／`good`：成功 |
| 條目 `./gone`、`../outside`、`npm`、名稱 `../x`：exit 1 | 只改該值為合法：可安裝 |
| `add` 缺 `name`／含空白／`builtin`／`{ bad`／路徑不存在：設定不變、無新目錄 | 只修正該項：寫入 |
| 使用者設定 `{ bad`、`[]`、鍵值非物件：exit 1、不變 | 合法設定：寫入 |
| 專案層註冊：不列出、警告一次 | 同內容放使用者層：列出 |
| 已裝 `good@aa` 後 `good@bb`：exit 1 | 未裝 `good@aa`：成功 |
| 連到外掛外的連結未進複本（無 `plugin.json` 外掛，見確認 1） | 改指外掛內：有 |
| `search x`：非 0 | `list`：exit 0 |

另驗：AC-063-06、07（技能出現在送往 stub 的請求）、先 `zz` 後 `aa` 取 `good@zz`（反序取 `aa`）、資料目錄 `good-mk`、舊登錄檔照常載入、佔位紀錄被取代並保留 `options`。

## 前提失效的既有測試（依新行為改寫，不放寬斷言）

`d093_plugin_install_marketplace_found`、`sa130_plugin_install_json`、`d329_damaged_registry`、`d266_plugin_output`（search／info）、`sa063_uninstall_keeps_skills.rs`（約 132、137 的 `@x`）、`known_marketplace/tests.rs`（隨檔刪除）。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。`agent/src/plugin.rs` 在 baseline，不得增大。
- 本機不跑 `cargo test`／`cargo build`。`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa083_`（項數大於 0），另跑 `d263_`、`d092_`、`d267_`、`d312_`、`sa063_`、`sa348_`、`sa384_`、`d093_`、`sa130_`、`d329_`、`d266_`。
- 不執行 `task_pr.py`、不合併；不用 `git add -A`、`git stash`、`git reset --hard`。
- `<wt>/docs/usage.md` 外掛一節（約 665～737 行）更新 `marketplace`、`validate`、刪「已知限制（SA-083）」（標「v0.12.0 起，尚未出版」）；筆記追加於 `<wt>/docs/notes/swe/SA-083.md`。
- CC 未實測的行為不自行推定，在 Reply 寫「ask sa」。結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## 派工前確認

1. **pm：** 設計第 7 節第 6 點與 FR-063-13 衝突（FR：本機外掛直接從原目錄載入；設計：無 `plugin.json` 者用複本）。未查到回覆，需裁決並補進 REQ。
2. **sa：** `install name@mk --version X` 的行為（REQ、設計未寫；現行 `--version` 覆蓋清單版本）。
3. **lead：** 與 SA-050 的互動（後合者把 `marketplace add`／`remove` 加進受限模式清單）。
4. **qa：** `tests/acceptance/SA-083.sh` 5a 仍要求 `uninstall` 刪 `~/.claude/skills/<名稱>`，與 AC-063-05 的 PM 裁決相反，需更新。
5. backlog `[no-redo-dispatch]` 仍在，列內排序可能過時，派工時一併處理。
6. 083b、083c 另開單，三張依序合入；083a 合入後 SA-083 仍不能標 Done。

## Reply

### Lead 定案（2027-01-01）

- 第 3 點：由後合者把 `marketplace add`／`remove` 加進受限模式清單。083a 先合時寫進筆記，SA-050 第 2 批合併前核對。
- 第 1 點等 pm、第 2 點等 sa；兩點都有答案且前置合入後才派。083b、083c 依序另開。
- 第 1 點 PM 已裁決（2027-01-01）：照 FR-063-13，本機外掛**原地載入**，不採用設計第 7 節第 6 點的複本。依此刪去複本相關的做法與測試列；連結指到外掛外的檢查改為載入時判定。

### PM 定案（2027-01-01，REQ-063 末節）：取代「派工前確認」第 2 點

- `install 名稱@marketplace --version X`：非零結束、不安裝、登錄檔不變，訊息說明版本由 marketplace 決定。CC 沒有這個旗標。
- 其他來源的 `--version` 維持現狀。
- 測試：帶 `--version` → 非零、登錄檔位元組不變；對照：同一指令拿掉 `--version` → 安裝成功。本機路徑帶 `--version` → 行為與修改前相同。
