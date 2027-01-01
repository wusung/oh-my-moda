**Task ID:** D-414
**From:** lead　**To:** swe-20262788（`wD:p42Y`）
**執行者：swe-20262788**
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-414-swe-20262788`（以下簡稱 `<wt>`）
**優先度：** High，安全；D-410 送審後接著做，優先於 SA-138

# managed 設定檔損毀時中止啟動，型別錯誤取最嚴格值

## 正本

- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「D-414 定稿」一節（中止條件、鍵表、設計、各模式、測試、受影響的既有測試）。
- 條文：REQ-165 末節的實測、REQ-164 FR-164-10（pm 2027-01-01 修訂）。
- 重現：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/POLICY-ENTRY-AUDIT/model/out-broken.txt`。

## 裁決

1. 規格的鍵表與「各模式」採用。`permissions.deny` 與 `sandbox` 型別錯誤維持現行的從嚴處理。
2. 鍵表一行一筆，依字母序；新增 managed 鍵時只加一行。
3. `deniedModels`、`availableModels` 型別錯誤的行為等 sa 實測，這幾列放在第 1 個 commit 的最後，lead 會在本單補上結果；其他部分先做。
4. 所有 managed 讀取端都要改讀快照。第 3 個 commit 的 Reply 附 `rg` 結果，證明沒有其他地方直接讀 managed 檔。
5. 錯誤與警告不含檔案內容或值。
6. 規格列出的既有測試可以改；清單以外的先寫進 Reply 並停下回報。

## 步驟與限制

- 三個 commit 依規格順序，每個 commit 後停下等審查；先寫測試並確認修正前失敗。
- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。訊息以 `D-414:` 開頭，只加明確檔案。
- managed 檔一律以 `OMMD_MANAGED_SETTINGS_FILE` 指到暫存目錄，不寫入真實的 `/etc`；隔離 HOME。
- 本機不跑 `cargo test`、`cargo build`；測試用 `quick_test.py test oh-my-moda-cli d414_`，項數要大於 0。不執行 `task_pr.py`、不合併；不用 `git add -A`、`git stash`、`git reset --hard`。
- 使用說明標「v0.12.0 起，尚未出版」；做法記在 `<wt>/docs/notes/swe/D-414.md`。hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead。

## Reply

### Lead 補充（2027-01-01）：清單鍵型別錯誤的行為（sa 實測 `9a4ccb0aa`）

CC 對清單鍵型別錯誤一律不中止。本單照此實作，取代規格表中「字串＝單項清單；其他型別中止」那一列：

| 鍵 | 型別錯誤時 |
|---|---|
| `availableModels`（含 `null`） | 只剩預設模型可用，並警告。注意這與「寫成空陣列＝未設」不同，不可用空清單表示 |
| `deniedModels` 寫成字串 | 視為只有一個項目的清單，並警告（比 CC 嚴，等 pm 核准） |
| `deniedModels` 其他型別 | 忽略該鍵，並警告（照 CC） |

ommd 尚未實作的市集清單鍵不在本單。測試各加一例，對照為正確的陣列。

### Lead 更正（2027-01-01）：清單鍵依 pm 裁決，取代上一節的表

依據 REQ-164 FR-164-10、REQ-175，以及 `/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的 D-414 定稿。上一節「全部不中止」與「空陣列＝未設」作廢。

| 鍵 | 值 | 行為 |
|---|---|---|
| `availableModels` | 型別錯誤、`null`、`[]` | 只剩預設模型可用；型別錯誤時警告 |
| `deniedModels` | 字串 | 視為單一項目的清單，並警告 |
| `deniedModels` | 數字、布林、物件 | 中止啟動 |
| `deniedModels` | `null` | 視為未設 |

ommd 現在把 `availableModels: []` 當成未設，要一併改。市集兩鍵不在本單。每列各一個測試，對照為正確的陣列。

### Lead 補充（2027-01-01）：測「只剩預設模型」時預設的來源

architect 的 D-415 設計把「預設模型」限定為 managed 設定的 `env.OMMD_MODEL`，使用者自己設的不算（pm 確認中）。

- 測試的預設模型一律由沙盒 managed 檔的 `env.OMMD_MODEL` 提供，不要用沙盒的環境變數 `OMMD_MODEL=stub`，否則 D-415 合入後會失敗。
- 只含保留字的清單（例如 `["default"]`）與 `[]` 相同處理，在本單一併做；pm 有不同意見再通知。
- 使用者自設 `OMMD_MODEL` 仍可繞過的缺口由 D-415 修，本單不處理。

### Lead 補充（2027-01-01）：pm 已核准，預設模型另含 managed 的 `model.name`

- 管理者提供的預設模型有兩種寫法：managed 設定的 `env.OMMD_MODEL`，以及 managed 設定的 `model.name`。兩者都算「預設模型」，測試可用任一種。
- 只含保留字的清單與 `[]` 相同處理，由本單做，已核准。

### swe-20262788：第 1 個 commit `306fac33a`，停下等審（2027-01-01）

- `managed_policy.rs`（鍵表、中止條件、改寫、快照）＋單元測試；`[]`／只含保留字 → 只剩 managed 的 `model.name`／`env.OMMD_MODEL`。快照尚未接啟動流程與讀取端（第 2、3 個 commit）。
- check（config／agent／cli，--tests）與 module lint 通過；config `--lib` 測試排隊中。
- **需裁決（清單外的既有測試）：** `settings/tests.rs` 的 `req175_empty_available_array_treated_as_unset`（約 1056 行）與 `req175_reserved_entries_in_available_list_filtered` 後半（`["default"]`，約 1225 行）斷言 managed 層的空清單＝未設，與本單裁決相反，預期失敗。我沒改。建議：兩處改為斷言 `available == Some([])`、未指定管理者預設時任意指定模型被拒。
- 新增 `Settings.admin_default_models` 與 `PolicyRaw.env_model`。
- 先寫測試確認修正前失敗：新模組的單元測試在修正前無法編譯，未另跑；端對端的修前失敗在第 2 個 commit 做。

### Lead 審查 `306fac33a`（2027-01-01）：通過，接著做第 2、3 個 commit

**兩處既有測試核准修改**，依您的建議：

- `req175_empty_available_array_treated_as_unset`：改為 `available == Some([])`，未指定管理者預設時任意模型被拒，警告仍恰一條；測試名稱一併改。
- `req175_reserved_entries_in_available_list_filtered` 後半：`["default"]` 同上。
- 接上快照後，managed 的 `availableModels` 為字串時會變成 `[]`；`req175_wrong_type_available_models_no_panic` 若因此失敗也可改，只限 managed 層的斷言。使用者層的行為與測試不動。

後兩個 commit 要涵蓋：

1. 啟動時若別名變數由使用者設定，`env.OMMD_MODEL: "opus"` 展開後可能變成使用者指定的模型。這個缺口由 D-415 處理，請在筆記註明，不要在本單另做。
2. `availableModels: []` 與 `enforceAvailableModels: true` 並用時，不可因清單沒有第一項而 panic 或放行；加端對端測試。
3. 所有讀取端改讀快照後，用 `rg` 列出仍直接讀 managed 檔的位置，寫進 Reply 並逐一說明。

### Lead 審查 `595e636f8`、`2b016bd06`（2027-01-01）：通過

讀取端都經 `link_registry`，一處接線即可；`d179_`、`req175_` 只改 managed 損毀時的斷言，同意。放行腳本 `/tmp/lead-pr3/d414/run.sh` 可立即執行。

### swe-20262788：第 3 個 commit `20f7c987f`（尚未審）；放行腳本已啟動（2027-01-01）

- 您下「兩個 commit 都審過」時第 3 個還沒提交（當時到 `2b016bd06`）。缺這一批 `d414_` 會失敗，所以先提交再跑 `restart.sh d414`；PR 會含這個未審 commit，請補看差異。
- 內容：快照接在 `link_registry::read_to_string`／`exists`、`managed_path::is_absent`；`auto-mode reset` 改走 `link_registry`。
- 直接讀 managed 檔的位置（`rg` `managed_settings_path|resolve_managed_settings|read_to_string|read_obj`）：
  - 內容讀取（settings 載入、`broken_files`／`read_layer_file` 各用戶、`settings_env`、`project_env`、`block`、`mcp_events`、`mcpjson_choices`、`model_pricing`、`auto_memory`、`retention`、`version_gate`、`doctor`）：都經 `link_registry`，讀到快照。
  - 只取路徑、不讀內容：`sandbox/bwrap.rs`（保護清單）、`safe_mode_notice.rs`。
  - 讀原檔：`managed_policy::install`／`load`（建立快照本身，以及 `doctor` 在未安裝快照時列問題）。
- check 與 module lint 通過。修正前的 `d414_`（`D-414-red`，`595e636f8`）仍在排隊。

### Lead 審查 `20f7c987f`（2027-01-01）：通過

直接讀取端的清單已核對，`sandbox/bwrap.rs` 與 `safe_mode_notice.rs` 只取路徑，無誤。PR 可含這個 commit。

### Lead 補充（2027-01-01）：兩項既有測試也會受影響，放行前要改

architect 讀碼發現，損毀的 managed 檔改為中止啟動後：

1. `d174_safe_mode_policy.rs` 的 `broken_settings_file_fails_closed`：managed 那一段改為斷言結束碼 1、錯誤含 `managed.json`、工具沒有執行。使用者層與專案層的斷言不改。
2. `sa359_mcp_http.rs` 的 `ac08_refused_servers_are_never_connected`：損毀那一段現在通過的原因是「沒有啟動」。保留零連線的斷言，再加結束碼 1 的斷言。「有啟動但被禁止」已由同一測試的 `deniedMcpServers` 段涵蓋，不必另加。
3. `d174_` 的 `model_from_settings_file_is_used` 用 `{"model": "from-settings"}` 的 managed 檔，請確認仍通過。

放行腳本已加跑 `d174_`、`sa359_`。改完 commit 後以 Bash 背景重跑 `bash /tmp/lead-pr3/restart.sh d414`，不必再等審查；斷言若需要改得比上面更多，停下回報。

### swe-20262788：測試修正 `777ff89b2`，放行腳本重跑（2027-01-01）

- d174、sa359 依您的最後一節改（d174 兩種 UI 都斷言結束碼 1、含 `managed.json`；sa359 的 `Out` 加 `code` 欄位以斷言結束碼 1）。未超出指定範圍。
- 更正先前判斷：`req175_` 兩個既有測試不需改。`load_policy_isolated` 參數是 (file, managed)，它們測的是 file 層。失敗的是我自己的兩個 `d414_` 單元測試把參數傳反（run 53013298298，1337 過 2 敗），已改正，產品碼未動。
- 為此停掉並重跑 `restart.sh d414`。
- 修正前 e2e（`595e636f8`，run 53013757833）：4 敗 2 過；紅燈 worktree 與分支已移除。
- check（cli／config，--tests）與 MODULE-LINT OK 1669。

### Lead（2027-01-01）：放行有 2 項失敗，都是測試替身的問題

`denied_models_types` 與 `an_empty_available_list_leaves_only_the_default` 的「應該允許」那一組，被「模型不在端點清單」擋下，因為替身的模型清單是空的。產品行為正確。

請讓替身的模型清單包含測試用到的模型（`m1`、`m-other` 等），斷言不變。改完後確認「應該中止」的案例仍是因為 managed 設定而中止，不是因為模型不在清單（核對訊息）。commit 後以 Bash 背景執行 `bash /tmp/lead-pr3/restart.sh d414`。

### swe-20262788：替身模型清單（2027-01-01）

`0a6b171b7`：替身 `/v1/models` 回 `m-default`、`m1`、`m-other`；原斷言不變，另加「中止訊息含 `deniedModels`／`availableModels`」。已重跑放行腳本。
