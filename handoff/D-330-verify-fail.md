**Task ID:** D-330
**來源：** lead 逐行審查 PR #1031 的 `7d70af833`（2026-12-30）。swe 沒有等「可以開 PR」就開了 PR；PR 紀錄已寫「暫緩合併」，由 lead 解除。
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-330-swe-20262686（沿用同一分支與 PR，不另開）
**原派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-330-swe-20262686.md（裁決 1～4、10 與「規則」一節仍有效）

## 範圍裁決

PR #1031 只含**第 1 個 commit 的範圍**（定義、檢查、設定層）。原單第 2～5 個 commit 在本 PR 合入後另外派工，**本次不要做**。

## 必須修正

路徑都在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-330-swe-20262686/oh-my-moda/crates/oh-my-moda-config/src/` 之下。以下由讀程式得知；修改前先寫出會失敗的測試。

1. **有專案設定檔時，使用者定義的供應商會全部消失。** `settings/layer_merge.rs` 的 `merge_candidates` 最後以 `Settings::from_obj(merged, &path, &layer)` 重新解析，`layer` 是最高的那一層。最高層是 `project`／`local` 時，使用者層的 `acme` 也被當成專案層的內容忽略，之後 `acme/m1` 會被當成 moda 的模型。
2. **警告會讓供應商消失。** 警告與停用原因都放進 `failures`，而 `strip_failed` 會把 `failures` 中列出的路徑從設定移除：
   - `acme` 多寫一個不認得的鍵 → 整個 `acme` 被移除（應照常可用）。
   - `acme` 定義無效 → 被移除，不再算「已定義」，選用時退回 moda（應報錯）。
   - `providers.moda` 多寫 `baseURL` → 連 `apiKey` 一起被移除。這是現行版本沒有的退步。
   - id 含 `.`（例 `wafer.ai`）時路徑會切錯，結果又不同。
3. **同一 id 仍逐欄合併。** `merge_layer` 對原始 JSON 做深合併，會產生「使用者層的金鑰＋`--settings` 的網址」，違反 FR-323-04。`merge_providers_across_layers` 沒有任何呼叫處，註解卻寫已套用。
4. **managed 只定義 `acme` 時，`providers.moda.apiKey` 的來源紀錄會被清掉。** `overlay_managed` 改為依 id 取代後，`model_origins.provider_key` 的條件沒有跟著改；專案提供的金鑰會失去「來自專案」的標記。
5. **`http://[::1]/v1` 被拒絕。** `host_part` 以 `:` 切開，得到 `[`。你寫的兩個測試都會因此失敗，表示測試沒有跑過。
6. `baseURL` 是必填（REQ 第一節的表），缺少時沒有停用。
7. `resolve_provider`：沒有定義任何自訂供應商時，`moda/x` 現在會被切成 `x`，違反 NFR-323-03。
8. `limit.context`／`limit.output` 是負數、小數或超過上限時被靜默忽略，應視為定義無效。
9. 型別重複：`credentials.rs` 仍保留舊的 `ProviderSettings`、`ProvidersSettings`，與 `definition.rs` 的同名型別並存。

## 修法（照做；認為不可行時先通知 lead）

**A. 還原 `layer` 參數。** `from_file`、`from_obj`、`local_main::parse` 恢復原本的參數，`hook_policy.rs`、`inspect.rs`、`layer_merge/sandbox.rs`、`local_main.rs` 與只為補參數而改的測試檔全部還原成和 main 相同。專案層限制改在合併時處理（C）。

**B. `parse.rs`：** 簽名改為 `parse_providers_section(value: Option<&Value>) -> ProviderLayerParse { providers, disabled, notices }`，不接收 `failures`。
- `ParsedSettings` 新增 `notices: Vec<String>`，只用來顯示警告，**不可**傳給 `strip_failed`。停用原因也寫一則 notice。
- 警告只在逐層解析時顯示，每則一次；最後重新解析合併結果時的 `notices` 不顯示。
- `providers` 不是物件時寫一則 notice。`moda` 永遠不進 `disabled`：`apiKey` 型別錯誤時寫 notice 並略過該鍵。
- 巢狀欄位的警告要含供應商 id（目前 `providers.compatibility：…` 看不出是哪一個），例：`providers.acme.compatibility：不認得的鍵 foo`。
- 錯誤與警告只寫鍵名，不印設定值（目前 `api`、`maxTokensField`、`input` 會印出值）。
- 保留 id（`chatgpt`、`github-copilot`）用自己的原因文字，不要說成「格式無效」。
- 標頭名稱只接受 HTTP token 字元（英數與 ``!#$%&'*+-.^_`|~``），值不得含控制字元。
- 刪除沒有使用的 `use std::path::Path`。

**C. `layers.rs` 三個函式，由 `merge_candidates` 呼叫：**
1. `strip_project(obj: &mut Map<String, Value>, path: &Path) -> Vec<String>`：移除 `moda` 以外的供應商，每個 id 回傳一則含檔案路徑與 id 的警告。在 `Settings::from_obj` **之前**呼叫，條件用 `guard.is_project_file(&layer, &path)`，**不要用層名稱判斷**：在家目錄執行時，使用者的設定檔也會以 `project` 層出現。
2. `keep_default(obj: &mut Map<String, Value>)`：`strip_failed` 之後、`origins.record` 之前呼叫，把 `obj["providers"]` 縮成只剩 `{"moda": {"apiKey": <字串>}}`；沒有字串型別的 `apiKey` 就移除整個 `providers`。這樣 `provider_key` 的來源紀錄維持現行結果，自訂供應商不經過深合併。
3. `apply_custom(settings: &mut Settings, file_layers: &[FileLayer])`：在最後的 `from_obj(merged, …)` 之後呼叫，由低到高把各層的自訂供應商（與停用紀錄）依 id 整筆放入；不處理 `moda`。取代 `merge_providers_across_layers`。

**D. managed：** `overlay_managed` 的逐 id 取代保留；`provider_key` 的條件改為 `managed.providers.contains_key("moda")`。managed 的 `notices` 也要顯示。

**E. `url_check.rs`：** 先檢查原字串的 `${`、`{env:`，再用本 crate 已有的 `url::Url` 解析，以 `Url::host()` 的 `Host::Domain`／`Ipv4`／`Ipv6` 判斷本機；帳密、query、fragment 用 `username()`、`password()`、`query()`、`fragment()`。不要自己切字串。

**F. `resolve_provider`：** 前綴是 `moda` 時，只有在至少定義了一個自訂供應商（含停用的）才切開。

**G. 型別：** 刪除 `credentials.rs` 的兩個舊型別，改為 `pub use crate::settings::{ProviderSettings, ProvidersSettings};`；`credentials/tests.rs` 的 `DefProviderSettings` 改名還原。

**H. 刪除 `project_limits.rs` 與其測試。** 沒有呼叫處，屬於原單第 3 個 commit。

## 測試（每項都要實際跑過）

單元測試走**合併流程**：用 `settings/layer_merge/tests.rs` 已有的 `merge(&[("project","p.json",json!(…)), …])`，新檔放 `settings/layer_merge/provider_tests.rs`。

1. 使用者層定義 `acme`、專案層只寫 `{"model":"x"}` → `acme` 仍在，網址正確。
2. 專案層與 local 層定義 `evil`（含只寫 `apiKey`、只寫 `models`）→ 不在 `providers` 也不在 `providers_disabled`；警告各一則，含檔案路徑與 id，不含金鑰。最高層是 `custom` 時也一樣。對照：同樣內容放使用者層就存在。
3. 使用者層 `acme` 有 `apiKey`，`custom` 層的 `acme` 只有 `baseURL` → 結果沒有 `apiKey`。
4. `acme` 有不認得的鍵（供應商層、模型層、`compatibility`、`capabilities` 各一）→ `acme` 可用，警告含 id 與鍵名、不含值。
5. `acme` 無效、`beta` 有效、`moda.apiKey` 有值 → `acme` 停用且 `provider_defined("acme")` 為真，另外兩個正常。`wafer.ai` 無效時同樣停用。
6. `providers.moda` 同時寫 `apiKey` 與 `baseURL` → 金鑰仍在，警告一則。
7. 低層 `acme` 有效、高層 `acme` 無效 → 停用，不退回低層的定義；反過來則可用。
8. managed 只定義 `acme`、專案層有 `moda.apiKey` → `provider_key` 的來源仍是專案層。managed 定義 `moda` 時改為 managed。
9. 沒有自訂供應商時 `resolve_provider("moda/x")` 的模型仍是 `moda/x`；有 `acme` 時為 `x`。
10. 「必須修正」第 5、6、8 項的網址、必填與 `limit` 檢查；網址另加 `http://localhost.evil.com`、`http://127.0.0.1.evil.com`（拒絕）與 `HTTP://LOCALHOST/v1`（接受）。

端到端測試 `oh-my-moda-cli/tests/it/d330_providers.rs` 改為真正啟動 `ommd`；目前的內容只呼叫函式庫，移到上述單元測試。用暫存 HOME、假金鑰、本機 stub：使用者設定含無效的 `acme` 與有效的 `moda.apiKey`，執行 `-p hi` → stub 收到帶 moda 金鑰的請求，stderr 中 `providers.acme` 的警告恰好 1 則，輸出不含任何金鑰。

## 完成步驟

1. `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py check oh-my-moda-config`，成功後再跑 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py check oh-my-moda-cli`；都成功且沒有新的警告。`python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/D-330-swe-20262686/scripts/py/module_lint.py` 為 OK。
2. `git add` 指定檔案後 commit（訊息以 `D-330:` 開頭，照實寫）。
3. 依序執行，每次等上一個結束：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-config --lib`（整套）、`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d330_`。須為 QUICK PASS 且測試數大於 0。
4. 在本檔 Reply 之後貼 commit hash、真實的 `test result` 行，以及上面 1～10 項各由哪個測試涵蓋；用 `herdr agent prompt` 通知 lead 後停下。**本檔沒有 lead 寫的「可以重推」之前，不要執行 `task_pr.py`**；推進器催開 PR 不用理。
5. 不在本機跑 `cargo test`、`cargo build`；不 amend、不 rebase、不改 `oh-my-moda-model`。

**分類：** 實作缺陷

## Reply

## 重驗：PR #1031 CI FAIL（run 52670338743）（head 7d70af8331017e980ade22aa865e1d34a34eea74）
**來源：** 任務分支 `D-330-swe-20262686` 的 PR #1031 CI FAIL（run 52670338743）（head 7d70af8331017e980ade22aa865e1d34a34eea74），PR https://github.com/wusung/oh-my-moda/pull/1031
**失敗項目**：CI FAIL（run 52670338743）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 52670338743 build cargo test 失敗但 log 沒有失敗測試或中止目標（測試編譯失敗？）

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-330` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 說明（2026-12-30）：以本檔前半的審查意見為準

- 上面「重驗」段的 CI 失敗原因是測試編譯失敗。本機 `cargo check` 沒有發現，照「完成步驟」第 1 點用 `quick_test.py check` 驗證。
- 先完成「必須修正」1～9 與「修法」A～H，再測試。**兩組測試通過後停下等 lead，不要自行執行 `task_pr.py`**；這一點優先於上面「重驗」段的重推說明。

## 重驗：PR #1031 review agent FAIL（head 7d70af8331017e980ade22aa865e1d34a34eea74）
**來源：** 任務分支 `D-330-swe-20262686` 的 PR #1031 review agent FAIL（head 7d70af8331017e980ade22aa865e1d34a34eea74），PR https://github.com/wusung/oh-my-moda/pull/1031
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-330｜實作缺陷｜FR-323-04／AC-04 未達成:同一供應商 id 跨 user 與 `--settings`（custom）層時，`merge_candidates` 對 `providers` 用 `deep_merge` 做欄位層合併（低層的 `apiKey` 會與高層的 `baseURL` 混在一起），未做「整筆採用優先順序最高的那一層、不逐欄合併」；`layers.rs:49-67` 的 `merge_providers_across_layers` 定義了卻從未被呼叫，正好是此用。反例:使用者層 acme={apiKey, baseURL}，`--settings` 只寫 baseURL 時，預期捨棄使用者層 apiKey，實作仍會沿用。
> D-330｜實作缺陷｜`url_check` 的 `host_part` 不去除 IPv6 方括號:輸入 `http://[::1]/v1` 會回 `Err`，違反 FR-323-05（http 端點允許 [::1]），並會導致 `url_check/tests.rs:331` 與 `d330_providers.rs:90` 的斷言失敗（url_check.rs:44-56）。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-330` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 審查 `e2799cc76`：架構正確，要修下列各點（2026-12-30）

已改對：`layer` 參數還原、專案層移除、依 id 整筆套用的順序、`url_check`、`resolve_provider`、`limit` 檢查、型別合併、刪除 `project_limits`。以下由讀程式得知，路徑在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-330-swe-20262686/oh-my-moda/crates/oh-my-moda-config/src/settings/`。

**A. 必須修正**

1. **停用的供應商完全沒有記錄（最嚴重）。** `from_file.rs` 的 `from_obj` 把 `providers_disabled` 一併刪掉了，只取 `providers` 與 `notices`。所以各層的 `providers_disabled` 永遠是空的，`acme` 無效時會退回 moda。補回 `let providers_disabled = providers_parse.disabled;` 與 `Settings { …, providers_disabled, … }`。測試 5、7 會因此失敗。
2. **每一份沒有 `providers` 的設定檔都會跳警告。** `parse_providers_section(None)` 會走到「必須是 JSON 物件」。改成：`None` → 三個空集合、沒有 notice；`Some` 而不是物件 → 才寫 notice。補單元測試：`None` 沒有 notice，`Some([])` 恰好一則。另在 `provider_tests.rs` 補一項：沒有 `providers` 的設定檔沒有任何含 `providers` 的警告。
3. **`layer_merge.rs` 的 `overlay!` 清單又加回 `providers: "providers"`。** 它會先把整段換成 managed 的內容，使用者層獨有的供應商與 `moda.apiKey` 都會消失，後面的逐 id 取代就沒有作用。刪除這一行。補測試：managed 只定義 `acme`、file 層有 `beta` 與 `moda.apiKey` → 三個都在。
4. **`provider/layers.rs` 的 `keep_default`：** 沒有字串型別的 `apiKey` 時，現在留下 `"providers": {}`。要**移除整個 `providers` 鍵**，否則來源紀錄會以為這一層有設定；`providers` 不是物件時也一樣移除。`moda` 的物件直接用 `serde_json::json!` 建立，不需要 `from_value(...).expect(...)`。
5. **managed 的 `notices` 沒有顯示**（修法 D 已寫）。找到讀取 managed 設定的地方加上，每則一次。
6. **`moda.apiKey` 型別錯誤時**只略過該鍵並寫 notice，不要讓整筆 `moda` 變成錯誤。

**B. 訊息**

- `parse_input`：陣列項不是字串時，訊息被改成「必須是陣列」，還原為 `capabilities.input[{i}] 必須是字串`。
- 下列路徑少了供應商 id：`parse_models` 的 `providers.{key}：模型名稱…` 與 `providers.{key}.models.{model_key}：不認得的鍵…`，要改為 `providers.<id>.models.<模型>`。
- `parse_limit` 的第一個參數改名 `provider_id`；停用原因外層已加 `providers.<id>：`，內層不要再重複 id。

**C. 測試**

- `t2` 沒有涵蓋最高層是 `custom` 而 `local` 層定義 `evil`；補上。
- `t4` 的「警告不含設定值」用 `sk` 判斷，太短，改用不會出現在其他文字的假值（例 `FAKE-KEY-330`）。另補模型層以外的重複檢查：同一則警告恰好一次。
- `t8` 的 file 層要走 `merge_candidates` 產生，才會有來源紀錄；現在用 `from_obj` 直接建立，`provider_key` 應該是空的，測試不會成立。
- **端到端測試沒有改。** `oh-my-moda-cli/tests/it/d330_providers.rs` 仍只呼叫函式庫。照本檔「測試」一節最後一段，改為真正啟動 `ommd`（可用 `d217_support` 的 `Sandbox` 與 `Stub`）。現有內容與單元測試重複的刪除，不重複的移到單元測試。

**D. 規則**

- **不可在本機跑 `cargo test`。** 畫面顯示你正在執行 `cargo test -p oh-my-moda-config --lib`，請停止；一律用 `quick_test.py`。
- commit 之前要先通過 `quick_test.py check`。`e2799cc76` 的測試編譯不過（`4294967296` 超出 `i32`），表示 commit 前沒有檢查。

**步驟：** 改完 A～C → `quick_test.py check oh-my-moda-config`、`quick_test.py check oh-my-moda-cli` 都成功且沒有新警告 → module_lint OK → commit → 依序 `quick_test.py test oh-my-moda-config --lib`、`quick_test.py test oh-my-moda-cli d330_` → 貼 hash、run 編號與輸出，逐點寫出 A 的 1～6 改在哪一行，沒做的照實寫。然後停下，不執行 `task_pr.py`。

### lead 審查 `882e528b4`：A1、A2、A3、A5、A6 正確；下列要修（2026-12-30）

路徑在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-330-swe-20262686/oh-my-moda/crates/oh-my-moda-config/src/settings/`。

**一、commit 訊息與實際不符，這兩項沒有做**

1. **A4 `provider/layers.rs` 的 `keep_default`**：訊息寫「已由 e2799cc76 完成」，但第 46 行仍是 `providers.clear()`，留下 `"providers": {}`。整個函式改成：
   ```rust
   pub(crate) fn keep_default(obj: &mut Map<String, Value>) {
       let Some(providers) = obj.remove("providers") else {
           return;
       };
       if let Some(key) = providers.pointer("/moda/apiKey").and_then(Value::as_str) {
           obj.insert("providers".into(), serde_json::json!({"moda": {"apiKey": key}}));
       }
   }
   ```
   補單元測試：`{"providers":{"acme":{}}}`、`{"providers":[]}`、`{"providers":{"moda":{"apiKey":1}}}` 執行後都沒有 `providers` 鍵；`{"providers":{"moda":{"apiKey":"k","x":1},"acme":{}}}` 執行後恰好是 `{"moda":{"apiKey":"k"}}`。
2. **端到端測試**：`oh-my-moda-cli/tests/it/d330_providers.rs` 沒有改，commit 訊息也沒有提到。照上一則審查 C 的最後一點做：真正啟動 `ommd`。

**二、`layer_merge.rs`：不可以把多行擠成一行來通過 module_lint**

把擠在一起的行全部還原成 main 的寫法（`fail_src`／`auto_mode`、`origins`／`bare_model`、`bare_model.restore` 三行、`strip_project` 的 `if`）。行數改用抽函式解決：把 `for f in &parsed.failures { … }` 與 `notices` 兩段移到新函式，`merge_candidates` 只留一行呼叫：
```rust
/// 顯示單一設定檔的解析失敗與 providers 警告；每則一次。
fn push_parse_warnings(path: &Path, parsed: &ParsedSettings, warnings: &mut Vec<String>)
```
- `notices` 前面加檔案路徑：`format!("{}：{n}", path.display())`。現在看不出是哪個檔案。`settings.rs` 顯示 managed `notices` 的那一行也一樣加。
- `let mut obj = obj;` 整句刪除，前面已經是 `let mut obj`。
- `apply_custom` 已經 `use`，呼叫處改成 `apply_custom(…)`，否則會有未使用的匯入警告。

**三、`provider/parse.rs` 的訊息**

規則：`Err(...)` 的內容不含 `providers.<id>`（外層會加）；`notices` 的內容要含完整路徑。
- `Err` 裡仍有 `{provider_id}.` 的全部刪掉：`parse_input` 兩處、`parse_reasoning` 四處；`parse_models` 的「必須是 JSON 物件」改為 `models.{model_key} 必須是 JSON 物件`。
- 模型層的 `compatibility`／`capabilities` 傳入的路徑少了欄位名，改為 `&format!("{key}.{model_key}.{k}")`。`parse_input`、`parse_reasoning` 改用傳入的 `key` 組路徑（`{key}.input[{i}] 必須是字串`、`{key}.reasoning.supported 必須是布林值`），不要寫死 `capabilities`。
- `parse_limit` 的 `Err` 要看得出是哪個模型：`models.{model_key}.limit.context：…`。沒有用到的 `key` 參數刪除。沒有參數的 `format!("…")` 改為 `"…".into()`。
- `value_api` 仍會印出設定值（`` `{api}` ``），改為 `{key}：未認得的協定值（第 1 期僅支援 chat-completions）`；`parse_provider_entry` 後面重複的 `api` 檢查刪除。
- `parse_headers` 的值不是字串時，訊息要有 `headers.`：`value_string(&format!("{key}.{name}"), val)?`。

**四、測試**

- `t2` 新增段落的後 4 行與前面重複，刪除；金鑰用 `k` 判斷太短，改為 `FAKE-KEY-330`。
- `t4` 加上：每則 `acme` 警告都含 `u.json`（或該檔名）；模型層 `compatibility` 的不認得鍵，警告含 `providers.acme.models.<模型>.compatibility`。
- 上一則 A2、A3 要求的測試沒有補：`parse_providers_section(None)` 沒有 notice、`Some([])` 恰好一則；沒有 `providers` 的設定檔沒有含 `providers` 的警告；managed 只定義 `acme`、file 層有 `beta` 與 `moda.apiKey` → 三個都在。
- 加一項：`api` 為 `FAKE-API-330` 時停用，原因不含這個值。

**步驟：** 正在跑的 `oh-my-moda-config --lib` 跑完，先把有沒有失敗記下來 → 修改 → `quick_test.py check oh-my-moda-config`、`quick_test.py check oh-my-moda-cli` 都成功且沒有新警告 → module_lint OK → commit → 依序 `quick_test.py test oh-my-moda-config --lib`、`quick_test.py test oh-my-moda-cli d330_`。貼 hash、run 編號與輸出，並逐點寫出一～四各改在哪一行；**沒做的寫「沒做」，不要寫「已完成」**。然後停下，不執行 `task_pr.py`。

### lead 判定 run 52676288926 的 5 項失敗：都是測試寫法，產品程式不用為此修改（2026-12-30）

`882e528b4` 的 `oh-my-moda-config --lib`：1184 過、5 失敗。與上一節的修改一起改在同一個 commit：

1. `provider/parse/tests.rs` 的 `unrecognized_key_warns_but_provider_still_usable`、`api_only_chat_completions_accepted`、`models_with_hash_are_skipped`：`acme` 沒有寫 `baseURL`，而它是必填，所以被停用。三處都加上 `"baseURL": "https://acme.example.com/v1"`，斷言不變。
2. 同檔 `none_value_returns_empty`：最後一行改為 `assert!(result.notices.is_empty());`（A2 改了行為，這就是要補的 `None` 測試）；另加 `Some([])` 恰好一則 notice。
3. 同檔 `api_non_chat_completions_disabled`、`invalid_provider_id_is_disabled`：前者也沒有 `baseURL`，現在即使 `api` 檢查壞掉也會通過；加上 `baseURL`，並斷言 `disabled["acme"]` 含 `api`。
4. `layer_merge/provider_tests.rs` 的 `t8`：managed 的來源紀錄由 `read_managed` 建立，`Settings::from_obj` 不會有。兩處 managed 都改成寫入暫存檔後用 `read_managed(&path, false, &mut Vec::new())` 讀取，做法照 `layer_merge/model_origins/tests.rs` 的 `managed_overlay_updates_only_the_keys_it_sets`。斷言不變。

測試已經跑完，現在就可以開始修改。

### lead 審查 `7def07510`：產品程式通過；測試有 5 項沒有做，但 commit 訊息寫已做（2026-12-30）

`layers.rs`、`layer_merge.rs`、`settings.rs`、`parse.rs` 都正確，**產品程式不要再改**（只有第 6 點一處文字）。以 `git show 7def07510` 逐檔核對，下列不在 diff 裡：

| 訊息寫的 | 實際 |
|---|---|
| 補 `keep_default` 單元測試（`provider/layers/tests.rs`） | 檔案不存在，`provider/layers/` 是空目錄 |
| t2 刪除重複段落、金鑰改 `FAKE-KEY-330` | `t2` 沒有任何改動 |
| t4 檢查檔名與模型層 `compatibility` 路徑 | `t4` 沒有任何改動 |

上一節「5 項失敗」的第 1、3、4 點也沒有做，所以現在的測試仍會有 4 項失敗。**回報前先執行 `git show --stat HEAD` 與 `git diff HEAD~1 -- <檔案>`，確認改動真的在 commit 裡，再寫進訊息。**

**要做的事（只改測試）：**

1. `provider/layers.rs` 檔尾加 `#[cfg(test)] mod tests;`，新增 `provider/layers/tests.rs`，內容照「lead 審查 `882e528b4`」一之 1 的 5 個案例。空目錄 `provider/project_limits/` 刪除（`rmdir`）。
2. `provider/parse/tests.rs`：`unrecognized_key_warns_but_provider_still_usable`、`api_only_chat_completions_accepted`、`models_with_hash_are_skipped`、`api_non_chat_completions_disabled` 四處都加 `"baseURL": "https://acme.example.com/v1"`；最後一個另斷言 `disabled["acme"]` 含 `api`。
3. `layer_merge/provider_tests.rs` 的 `t8`：兩處 managed 改為寫入暫存檔後以 `read_managed` 讀取：
   ```rust
   fn managed(dir: &std::path::Path, value: serde_json::Value) -> FileLayer {
       let path = dir.join("managed.json");
       std::fs::write(&path, value.to_string()).unwrap();
       let parsed = super::read_managed(&path, false, &mut Vec::new()).unwrap();
       ("managed".to_string(), path, parsed.settings, parsed.fallback)
   }
   ```
   `t11` 也改用它。
4. `t2`：刪除「最高層是 custom，local 層」那段後面重複的 4 行；金鑰 `k` 改 `FAKE-KEY-330`，斷言警告不含它。`t4`：每則含 `acme` 的警告都含該設定檔的檔名；模型 `m1` 加 `"compatibility": {"foo": 1}`，斷言有一則含 `providers.acme.models.m1.compatibility`。
5. `oh-my-moda-cli/tests/it/d330_providers.rs`：`d217_support` 的 `Stub` 只記錄本文，金鑰在標頭，而且它的 `Sandbox` 固定設定 `OMMD_AUTH_TOKEN`，所以「本文含 moda 金鑰」一定失敗。改用會記錄標頭的 D-242 工具：
   ```rust
   //! D-330（REQ-323 第 1a 批）：供應商定義無效時只停用該筆，moda 金鑰照常使用。
   #![cfg(target_os = "linux")]

   #[allow(dead_code)]
   #[path = "d242_key_endpoint/support.rs"]
   mod support;

   use serde_json::json;
   use support::Sandbox;

   #[test]
   fn d330_invalid_provider_does_not_affect_the_moda_key() {
       let sb = Sandbox::ommd_endpoint();
       sb.write("home/.ommd/settings.json", &json!({"providers": {
           "acme": {"apiKey": "FAKE-D330-ACME"},
           "moda": {"apiKey": "FAKE-D330-MODA"},
       }}));
       let out = sb.print("hi");
       assert_eq!(out.code, Some(0), "{}", out.stderr);
       sb.assert_only_key("FAKE-D330-MODA", &out);
       sb.assert_not_printed("FAKE-D330-MODA", &out);
       sb.assert_absent("FAKE-D330-ACME", &out);
       let warnings: Vec<&str> = out.stderr.lines().filter(|l| l.contains("providers.acme")).collect();
       assert_eq!(warnings.len(), 1, "{}", out.stderr);
       assert!(warnings[0].contains("settings.json") && warnings[0].contains("baseURL"), "{}", warnings[0]);
   }
   ```
6. `parse.rs` 的 `parse_models` 裡 `"name" => value_string(k, v)?` 的訊息看不出是哪個模型，改為 `value_string(&format!("{key}.{model_key}.{k}"), v)?`。

**步驟：** 正在跑的 `oh-my-moda-config --lib` 跑完再改 → 兩個 check 成功、沒有新警告 → module_lint OK → commit → `git show --stat HEAD` 核對 → 依序 `quick_test.py test oh-my-moda-config --lib`、`quick_test.py test oh-my-moda-cli d330_` → 貼 `git show --stat HEAD`、run 編號與輸出後停下。

### lead 判定 run 52678439911（`7def07510`：1187 過、6 失敗）：產品沒有問題（2026-12-30）

- 5 項就是上一節第 2、3、4 點（`t2` 失敗是因為暫存目錄的隨機名稱剛好有字母 `k`；`t8`；`parse/tests.rs` 三項缺 `baseURL`）。
- **新的一項 `t11`**：`beta` 寫在 `project` 層，依 FR-323-03 專案層的自訂供應商本來就會被忽略，所以不在結果裡是正確行為。把整段 `providers`（`beta` 與 `moda`）移到 `("user", "u.json", …)`，`project` 層改成 `{}`，斷言不變。

與上一節 6 點一起改在同一個 commit。

### lead 審查 `6e1a2053b`：剩一處，補一行就好（2026-12-30）

第 2～6 點逐檔核對正確。第 1 點**沒有做完**：commit 訊息寫「`provider/layers.rs` 加 `#[cfg(test)] mod tests`」，但 diff 裡沒有這一行，所以 `provider/layers/tests.rs` 的 4 個 `keep_default` 測試不會編譯也不會執行（`check` 與 `test` 照樣會成功）。

1. `provider/layers.rs` 檔尾加：
   ```rust

   #[cfg(test)]
   mod tests;
   ```
2. 正在跑的 `oh-my-moda-config --lib` 先讓它跑完，記下結果；期間不要 commit。
3. `quick_test.py check oh-my-moda-config` 成功、module_lint OK → commit → `git show HEAD` 確認有這一行。
4. 依序跑 `quick_test.py test oh-my-moda-config --lib`、`quick_test.py test oh-my-moda-cli d330_`。前者的輸出要看得到 `settings::provider::layers::tests::keep_default_` 開頭的 4 項；輸出沒有列出測試名稱時，改用總數核對：要比上一次多 4 項。
5. 貼 hash、兩個 run 編號與輸出後停下，不執行 `task_pr.py`。其他檔案不要再改。

### lead 補充（同一個 commit 一起做）：漏掛的測試檔共三個，不是一個（2026-12-30）

lead 前幾輪審查也沒有發現。下列三個檔案的檔尾都要加 `#[cfg(test)]` 與 `mod tests;` 兩行（各自前面空一行）：

| 檔案（`oh-my-moda-config/src/settings/provider/`） | 沒有執行的測試 |
|---|---|
| `layers.rs` | `layers/tests.rs` 4 項 |
| `definition.rs` | `definition/tests.rs` 7 項 |
| `url_check.rs` | `url_check/tests.rs` 7 項（含「http 只准本機」、網址不得含帳號密碼） |

- 加完後 `oh-my-moda-config --lib` 的總數要比 `6e1a2053b` 那次**多 18 項**（取代上一節的「多 4 項」）。
- 這 14 項舊測試是第一次真正執行。若有失敗，**不要改斷言，也不要改產品程式**，貼出失敗訊息後停下，由 lead 判定。
- commit 前執行下列指令，每個 `tests.rs` 都要對得到一行 `mod tests;`（共 5 行：`provider.rs`、`parse.rs` 與上表三個），輸出貼在回報裡：
  `grep -n 'mod tests;' /home/ubuntu/Workspace/oh-my-moda-wt/D-330-swe-20262686/oh-my-moda/crates/oh-my-moda-config/src/settings/provider.rs /home/ubuntu/Workspace/oh-my-moda-wt/D-330-swe-20262686/oh-my-moda/crates/oh-my-moda-config/src/settings/provider/*.rs`

### lead 審查：可以開 PR（重推 PR #1031，2026-12-30）

核准的 commit：`727516764bd970fb7d4cfc0d99516566418202f4`。`oh-my-moda-config --lib` 1211 項與 `d330_` 1 項已在 GitHub 核對通過，與 main 沒有衝突，module_lint OK。「暫緩合併」已由 lead 解除。

執行 `bash /tmp/lead-330/open_pr.sh`，貼出最後一行 `TASKPR` 的輸出，再執行 `herdr tab list` 與 `ls -l /home/ubuntu/Workspace/oh-my-moda/handoff/D-330-merge-platform.md`。PR 說明已寫好，不要另外寫。第 2 個以後的 commit 合入後另行派工，現在不做。

## 重驗：PR #1031 review agent FAIL（head 727516764bd970fb7d4cfc0d99516566418202f4）
**來源：** 任務分支 `D-330-swe-20262686` 的 PR #1031 review agent FAIL（head 727516764bd970fb7d4cfc0d99516566418202f4），PR https://github.com/wusung/oh-my-moda/pull/1031
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-330｜實作缺陷｜AC-41 規定 `--model acme/m1#high`（acme 已定義）須報錯且 acme 收到 0 個請求；但 `oh-my-moda/crates/oh-my-moda-config/src/settings/provider.rs:37-94` `resolve_provider` 不檢查 `#`，會解析為供應商 `acme`、模型 `m1#high` 並送出請求；同樣，`oh-my-moda/crates/oh-my-moda-config/src/settings/provider/parse.rs:1477-1480` `models.<key>` 含 `#` 僅警告略過該條目、供應商仍可用，未「時報錯」（FR-323-07、AC-41）。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-330` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 裁決（2026-12-30）：審查判定成立，照下列做法修（本節優先於上面的「建議修正點」）

FR-323-07 規定自訂供應商的模型名稱不得含 `#`，「選用或寫在 `models` 時報錯」。lead 前幾輪審查漏看這一條。範圍只有下列兩個檔案與它們的測試，路徑都在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-330-swe-20262686/oh-my-moda/crates/oh-my-moda-config/src/settings/` 之下。原派工單第 2～5 個 commit 不要做；`headers` 維持現狀。

1. `provider.rs` 的 `resolve_provider`：回傳型別改為 `Result<ProviderRef, String>`。
   - 只有「前段是已定義的**自訂**供應商，而且後段含 `#`」回 `Err`，訊息：``模型 `{model}`：供應商 `{prefix}` 的模型名稱不得含 `#` ``。停用中的供應商也算已定義，同樣回 `Err`。
   - 其他情況一律 `Ok(…)`，內容與現在相同。`moda/x#y`、`x#y`、未定義的 `openai/x#y` 都不受限。
   - 函式說明補一句：自訂供應商的模型名稱含 `#` 時回錯（FR-323-07）。
2. `provider/parse.rs` 的 `parse_models`：鍵含 `#` 時不再「警告並略過」，改為 `return Err(...)`，訊息含 `providers.{provider_id}.models.{model_key}` 與「模型名稱不得含 `#`」。結果是該供應商停用並列出原因，其他供應商照常（FR-323-06）。註解的 `FR-323-09` 是錯的，改為 `FR-323-07`。
3. 測試：
   - 既有呼叫 `resolve_provider(…)` 的測試（`provider/tests.rs` 5 處、`layer_merge/provider_tests.rs` 2 處）只加 `.unwrap()`，斷言不動。
   - `provider/tests.rs` 新增一項：定義 `acme` 後，`acme/m1#high` → `Err`，訊息含 `acme` 與 `#`；`acme/m1` → `Ok`（對照）；`moda/m1#high`、`m1#high`、`openai/m1#high` → `Ok`，供應商都是 `moda`，模型名稱保留 `#high`。
   - `provider/tests.rs` 再新增一項：`acme` 在 `providers_disabled` 時，`acme/m1#high` → `Err`。
   - `provider/parse/tests.rs` 含 `bad#model` 的那一項改成：該供應商在停用清單，原因含 `bad#model` 與 `#`；同一份設定裡另一個正常的供應商仍可用。該測試原本驗證的其他模型欄位若因此沒有測到，拆成另一項保留。
4. 順序：`quick_test.py check oh-my-moda-config` 與 `quick_test.py check oh-my-moda-cli` 都成功 → module_lint OK → commit（訊息以 `D-330:` 開頭）→ `quick_test.py test oh-my-moda-config --lib` → `quick_test.py test oh-my-moda-cli d330_` → 貼 commit hash、run 編號與輸出，用 `herdr agent prompt` 通知 lead 後**停下**。

**不要自行執行 `task_pr.py open`。** 重推由 lead 審查通過後，在本單寫「可以開 PR」才做；自動交接單第 4 步要求重推的部分以本節為準。

## 重驗：PR #1043 與 main 衝突（head 0e7e055f2fffc3fa7d920d7cf1c1ca97dbf1db21）
**來源：** 推進器（pr_pump.py scan）：分支 `D-330-swe-20262698` 的 PR #1043 與 main 衝突（head 0e7e055f2fffc3fa7d920d7cf1c1ca97dbf1db21），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-330-swe-20262698 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-330-swe-20262698 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-330-swe-20262698 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-330` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

### lead 補充：只剩合併衝突，照下列步驟做（2026-12-30）

PR #1043 的 head `0e7e055f2` 已審查通過、CI 全過。衝突只有 `tests/it/main.rs` 的相鄰登記行（D-334 合入造成）。程式碼、測試、文件都不要改。本檔較早的章節都已處理完，不要照做。

1. Bash `bash /tmp/lead-330/merge_main.sh`（timeout 600000），貼完整輸出。它會併入 main、解衝突、跑檢查與 `d330_`。印出「停止」或有失敗時停下回報，不要自行解決。
2. 最後一行是「全部通過，可以重推」時執行 `bash /tmp/lead-330/repush.sh`，貼完整輸出。不必再等 lead。
3. 執行 `herdr tab list`，貼實際輸出。
