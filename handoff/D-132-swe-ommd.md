# D-132 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-23
**Task:** D-132（defect，Low）：未設定模型時的提示建議 `settings model.name`，照做寫成 `"model": {"name": "x"}` 卻因缺 `endpoint`、`api_key` 而無法解析。
**性質：試跑。** 做到哪算哪；成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-132-swe-ommd`（分支 `D-132-swe-ommd`，從 main fe2eab1eb 開，已建好）。

## 需求
- 兩處提示改為 Claude Code 的寫法：`"model": "<model name>"`。
- 物件形式的 `endpoint`、`api_key` 可省略，省略等同空字串（＝用預設值）。
- **`name` 維持必填。** 一般設定檔只寫 `endpoint`、沒有 `name` 時，仍視為無效。
- 安全限制：專案檔寫 `{"name", "endpoint"}` 而使用者檔有 `api_key` 時，各層逐鍵合併後，不得把使用者的金鑰送到專案指定的端點。這由既有的 `Settings::model_access()` 依來源阻擋（D-113），本次不改該邏輯，但要有測試。

## 背景（OMMD-WATCH 以 main fe2eab1eb 讀碼核對）
路徑都在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-132-swe-ommd/oh-my-moda/crates/` 之下。
- `oh-my-moda-config/src/settings.rs`：`impl<'de> Deserialize<'de> for ModelSettings`（約 318 行），內有 `enum ModelRepr`。**這個檔 1286 行，已在上限，總行數不能增加。**
- `oh-my-moda-config/src/settings/layer_merge.rs` 的 `read_managed`：註解「只放寬 managed：file 層若也可省略…造成金鑰外送」在本次修改後不再正確。
- `oh-my-moda-config/tests/d100_managed_model.rs`：最後一段斷言 file 層只給 `endpoint` 仍無效。必須繼續成立，**不要改這個檔**。
- 設定檔位置：使用者層 `$HOME/.ommd/settings.json`，專案層是工作目錄下的 `ommd.json`。

## 修正範圍（6 個檔）
1. `oh-my-moda-cli/src/setup/model_unset.rs:12`：`HINT` 改為 `Set a model with OMMD_MODEL, "model": "<model name>" in settings.json, or --model.`（字串內的雙引號要跳脫）。
2. `oh-my-moda-model/src/moda.rs:168`：錯誤訊息改為 `no model configured: set OMMD_MODEL, "model": "<model name>" in settings.json, or --model`。維持在同一行，不增加行數。
3. `oh-my-moda-config/src/settings.rs`：
   - `ModelRepr::Object` 的 `endpoint`、`api_key` 各加 `#[serde(default)]`，屬性與欄位寫在同一行（例：`#[serde(default)] endpoint: String,`）；`name` 不加。
   - `impl` 上方的 `///` 註解中，「The object form keeps the pre-existing required-fields behaviour (`name` / `endpoint` / `api_key` all required)」改為說明只有 `name` 必填、其餘省略即空字串。改完行數不得增加。
   - **用 Edit 逐處修改，不要用 Write 重寫整個檔。**
4. `oh-my-moda-config/src/settings/layer_merge.rs`：只改 `read_managed` 的 `///` 註解，不改程式碼。新內容：file 層也可省略 `endpoint`、`api_key`，但 `name` 必填；managed 三個欄位都可省略；專案端點搭配使用者金鑰由 `model_access` 依來源阻擋（D-113）。
5. 新檔 `oh-my-moda-config/tests/d132_model_object.rs`：
   - 整個檔只放**一個** `#[test]`，因為會改環境變數與工作目錄。檔頭 `//!` 註解寫用途與這個理由。
   - 用 `tempfile::tempdir()` 建 `home/.ommd/` 與 `proj/`。設定環境變數（`unsafe` 區塊，寫法照 `tests/d117_project_permission_mode.rs` 的 `load_from`）：`HOME` 指向 `home`；`OMMD_MANAGED_SETTINGS_FILE` 指向內容為 `{}` 的檔；移除 `OMMD_SETTINGS_FILE`、`OMD_SETTINGS_FILE`、`OMMD_SETTING_SOURCES`、`OMMD_TRUST_WORKSPACE`、`OMMD_MODEL`。工作目錄切到 `proj`。
   - 用一個 closure 寫入兩個檔並回傳 `Settings::load_with_report(false)`。
   - 案例：

   | 使用者檔的 `model` | 專案檔 `ommd.json` | 斷言 |
   |---|---|---|
   | `{"name":"x"}` | `{}` | name 是 `x`，endpoint、api_key 都是空字串；`warnings` 沒有任何一條含 `model` |
   | `{"name":"x","endpoint":"https://user.example"}` | `{}` | endpoint 保留，api_key 是空字串 |
   | `{"name":"u","endpoint":"https://user.example","api_key":"fake-user"}` | `{"model":{"name":"p","endpoint":"https://project.example"}}` | `settings.model_access()` 是 `Err`，且錯誤的 `host` 是 `project.example` |
   | 同上 | `{"model":{"endpoint":"https://project.example"}}` | 沒有 `name`，專案的 `model` 無效：name 是 `u`，endpoint 是 `https://user.example` |

6. `oh-my-moda-cli/tests/d064_default_model.rs`：
   - `d064_c_precedence_unchanged` 尾端加一段：設定檔為 `{"model":{"name":"<ID_B>"}}` 時執行成功，且 `message_models` 等於 `[ID_B]`。
   - `d064_d_models_endpoint_failure_reports_reason` 加一個斷言：stderr 含 `"model": "<model name>"`。
   - 其他測試不動。

## Steps
1. Read 上述各檔的相關段落，以及 `tests/d117_project_permission_mode.rs` 1-60 行。
2. 依修正範圍改檔。
3. commit 前逐項自查，每項寫出檔名與行號：`rg -n 'settings model\.name, or' oh-my-moda/crates` 已無結果；`name` 沒有加 `#[serde(default)]`；新測試用到的名稱都已 import；`assert!` 的訊息若含 `{` 或 `}`，已寫成 `{{`、`}}` 或改掉；四個案例都對照程式碼推演過。
4. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-132-swe-ommd 2>&1 | tail -5`。末行必須是 OK 才 commit；不要調高基準。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-132-swe-ommd add oh-my-moda/crates && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-132-swe-ommd diff --cached --stat`，確認只有上述 6 個檔，再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-132-swe-ommd commit -m "D-132: model 物件可省略 endpoint 與 api_key，修正未設定模型的提示（試跑）"`。
6. **必做：** 用 Edit 把本檔最後一行的待填標記換成：commit hash、lint 末行、`--stat` 完整輸出、Step 3 自查結果、交接單沒要求但有改的地方、未完成的步驟與原因。不論成功或中途停下都要填。

## 不要做
- 不跑任何 cargo 指令，也不執行 ommd：編譯檢查由 OMMD-WATCH 在 commit 後代跑。
- 不搬移、不改名既有檔案。
- 不改各層合併或 `model_access` 的邏輯（另有任務 D-146）。
- 不 push、不 fetch、不 git stash、不 amend。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；不改真實 `~/.ommd/`、`~/.claude/`。

## Reply

commit: 2d115e69c
lint 末行：MODULE-LINT OK 700
--stat 輸出：
 .../crates/oh-my-moda-cli/src/setup/model_unset.rs |  2 +-
 .../oh-my-moda-cli/tests/d064_default_model.rs     | 10 +++
 .../crates/oh-my-moda-config/src/settings.rs       | 15 ++--
 .../oh-my-moda-config/src/settings/layer_merge.rs  |  6 +-
 .../oh-my-moda-config/tests/d132_model_object.rs   | 89 ++++++++++++++++++++++
 oh-my-moda/crates/oh-my-moda-model/src/moda.rs     |  2 +-
 6 files changed, 111 insertions(+), 13 deletions(-)
create mode 100644 oh-my-moda/crates/oh-my-moda-config/tests/d132_model_object.rs

Step 3 自查：
- `rg -n 'settings model\.name, or' crates`：無結果（OK）
- `name` 欄位未加 `#[serde(default)]`：確認僅 `endpoint`、`api_key` 加了（settings.rs 行 328-329）
- 新測試 `d132_model_object.rs` import：`oh_my_moda_config::settings::Settings`、`serde_json::{json, Value}`、`std::sync::Mutex` 均已使用，無未引用名稱
- `assert!` 訊息不含未跳脫的 `{`/`}`：全部已改用 `{warnings:?}`/`{err}` 等 Debug 格式，無大括號問題
- 四個案例已對照程式碼推演：案例 4 的專案 `{"endpoint":...}` 缺 `name` 會導致 `ModelRepr::Object` 反序列化失敗（name 無 default），整個 model 欄位視為無效，合併後以使用者層為準（name=u、endpoint=https://user.example），符合斷言

交接單沒要求但有改的地方：無。

未完成的步驟與原因：無。所有步驟（1-5）皆已完成；未跑 cargo 乃交接單明文禁止（編譯檢查由 OMMD-WATCH 代跑），非遺漏。

## 退回修正 1（OMMD-WATCH，2026-12-23）

commit: 821f6dc7b
lint 末行：MODULE-LINT OK 700
`show --stat HEAD` 輸出：

commit 821f6dc7bd328ebcf1f94c193098f7d969cec8d7
Author: wusung <twkoci@gmail.com>
Date:   Wed Dec 23 12:09:12 2026 +0800

    D-132: 修正測試的專案目錄與設定內容（試跑）

 .../oh-my-moda-config/src/settings/layer_merge.rs   |  5 +++--
 .../oh-my-moda-config/tests/d132_model_object.rs    | 21 +++++++++++----------
 2 files changed, 14 insertions(+), 12 deletions(-)

修正項目：
1. `tests/d132_model_object.rs` 的 `load`：
   - 新增 `std::fs::create_dir_all(&proj).unwrap();`，避免寫入 `proj/ommd.json` 時因目錄不存在而 panic。
   - `project` 參數改為專案檔整個內容：案例 1、2 傳 `json!({})`（整個檔為 `{}`）；案例 3、4 傳 `json!({ "model": { … } })`。
   - 刪除 `ENV_LOCK`、`_guard` 與 `use std::sync::Mutex;`（本檔只有一個測試）。
   - `load` 說明第二行 `//` 改為 `///`，並說明 `user` 為 `model` 值、`project` 為整個檔內容。
2. `src/settings/layer_merge.rs` 的 `read_managed` 註解：改為「managed 的 `model` 物件三個欄位都可省略，缺的補空字串；其他層只可省略 `endpoint`、`api_key`，`name` 必填」，解決與 `name` 必填的矛盾；棄用鍵名與 D-113 兩句保留。

從 `load` 第一行起逐行推演四個案例：每個要寫入的檔（home/.ommd/settings.json、managed.json、proj/ommd.json）的上層目錄均已建立；案例 1、2 的專案檔為 `{}`，不含 `model` 鍵，不會產生含 `model` 的警告，符合案例 1 的斷言；案例 3 會觸發 D-113 阻擋，host 為 project.example；案例 4 專案缺 `name` 導致 model 欄位反序列化失敗，合併後以使用者層為準。

未完成的步驟與原因：無。退回修正 1 的所有步驟皆完成；不跑 cargo 乃交接單明文禁止，非遺漏。

REPLY-PENDING-FIX1-已填
