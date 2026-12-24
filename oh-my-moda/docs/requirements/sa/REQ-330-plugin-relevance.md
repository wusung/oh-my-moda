# REQ-330：依工作內容建議外掛（marketplace 的 `relevance`）

**狀態：** 已採用（PM 2026-12-24，668f8432b）；同日補充只有 `cwd` 訊號與多個訊號的實測。**任務：** SA-379。
**來源：** https://code.claude.com/docs/en/plugins/relevance 、settings-reference 的 `pluginSuggestionMarketplaces`、`spinnerTipsEnabled`（2026-12-24 擷取）。實測：CC 2.1.357、ommd 0.10.0-rc.6，隔離 HOME、隔離的 `/etc`、斷網、本機 marketplace 與 stub。
**相關：** REQ-063（marketplace 與 `plugin validate`）、REQ-164 FR-164-18（`pluginSuggestionMarketplaces` 的生效條件，正本）、REQ-146（`/plugin` 分頁）、SA-304（`/plugin` 選單）、REQ-207（互動版面）。

# 功能描述
marketplace 的維護者可在外掛條目寫明「什麼情況下用得到這個外掛」。使用者的工作符合時，ommd 顯示安裝建議。只有管理者在 managed 設定允許的 marketplace 才會出現建議，而且不會自動安裝。

# 使用者故事
- 我在單位的基礎設施目錄啟動 ommd，看到單位有提供 Terraform 外掛，並知道安裝命令。
- 身為 marketplace 維護者，我用 `plugin validate` 在發布前找出 `relevance` 的錯誤。

# 現況與 Claude Code 行為
輸出在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/patrol-1224b/out/`：`t-*.txt`（互動）、`r-validate.txt`（驗證）；測試程式為 `h/t.py`、`h/r.py`。R7～R11 與多個訊號的結果在同一層的 `out2/*.txt`，每檔開頭有工作目錄、訊號、managed 與使用者設定；測試程式為 `h/t2.py`，marketplace 保留在 `mk2/<案例>/`。

**互動：** 外掛 `tf` 的訊號為 `cli: ["terraform"]`、`cwd: ["**/proj"]`，工作目錄是 `…/proj`，模型執行一次 `terraform version`。

| # | 條件 | 啟動時的通知 | `/plugin` 的 Discover |
|---|---|---|---|
| R1 | managed 列名並宣告來源 | `plugin suggestion: tf@mk · /plugin`，在輸入列上方靠右 | `tf` 排在最前面，說明前加上 `suggested for terraform commands` |
| R2 | managed 宣告來源，沒有列名 | 無 | 一般順序，無標示 |
| R3 | managed 列名，沒有宣告來源 | 無 | 一般順序，無標示 |
| R4 | 同 R1，外掛已安裝 | 無 | 不列出 `tf` |
| R5 | 同 R1，`spinnerTipsEnabled: false` | 無 | 仍排在最前面並標示 |
| R6 | 只有 `cli` 訊號 | 無 | 同 R1 |
| R7 | 只有 `cwd: ["**/proj"]` | 有 | 排在最前面，`suggested for this directory` |
| R8 | 只有 `cwd: ["infra"]`，在 `…/proj/infra` 啟動 | 有 | 同 R7 |
| R9 | 只有 `cwd: ["infra"]`，在 `…/proj` 啟動 | 無 | 一般順序，無標示 |
| R10 | 只有 `cwd: ["proj"]`，在 `…/proj`（repo 根目錄）啟動 | 無 | 一般順序，無標示 |
| R11 | 同 R7，`spinnerTipsEnabled: false` | 無 | 同 R7 |

R10 不符合的原因：樣式比對的是絕對路徑，以及相對於 repo 根目錄的路徑；在根目錄啟動時後者是空的，`proj` 兩者都不符合。要比對 repo 目錄本身的名稱，須寫成 `**/proj`。

第一次測試的 `t-cwd.txt`、`t-cwd-tipsoff.txt` 就是 R10 的設定，所以沒有通知與標示，與 FR-330-06、08 沒有衝突。另外 `t-cwd-tipsoff.txt` 沒有套用關閉提示的設定（測試程式的錯誤），**該檔作廢**，由 R11 取代。

**顯示的原因：** 本輪模型執行 `terraform version`、`curl http://a.test/x`，並讀取 `a.tf`、`package.json`。

| 單一訊號 | 文字 |
|---|---|
| `cli` | `suggested for terraform commands` |
| `hosts` | `suggested for a.test` |
| `cwd` | `suggested for this directory` |
| `filesRead` | `suggested for a.tf` |
| `manifestDeps` | `suggested from package.json` |

多個訊號同時符合時只顯示一個，依上表由上到下的順序。五種訊號兩兩組合共 10 組都測過；`cwd` 加 `cli` 對調書寫順序，結果相同。有 `cwd` 時，不論 Discover 顯示哪個原因，啟動通知都會出現。

等待模型時的建議（`Working with Terraform? Install the terraform-helpers plugin:`）為文件內容。R6 的第二輪顯示的是另一則內建提示，**沒有觀察到這則建議**。

**`plugin validate`：**

| 內容 | CC |
|---|---|
| 正確 | exit 0 |
| `relevance` 或 `signals` 有未知欄位 | 警告，指出欄位，exit 0 |
| `relevance` 不是物件 | 警告「載入時忽略」，exit 0 |
| 沒有 `signals`；`topic` 超過 64 字元；`cli` 超過 10 項；`cwd` 項目超過 256 字元；`hosts` 含協定、路徑或大寫；`manifestDeps` 的正規表示式無效 | 錯誤，指出欄位，exit 1 |

載入時，`topic` 過長 → `marketplace add` 成功，`plugin install` 該外掛 exit 1，說明條目無效。`hosts` 含協定 → 仍可安裝，與文件「超出限制時整個條目無效」不完全一致。

**ommd：** 原始碼沒有 `relevance`。`plugin validate ./mk`（marketplace 目錄）一律 exit 1，訊息為找不到 `SKILL.md`，屬 REQ-063 FR-063-06（SA-083）。

# 功能需求（FR）
## 欄位
- **FR-330-01 `relevance`：** 外掛條目的選填物件。

  | 欄位 | 內容 | 上限 |
  |---|---|---|
  | `topic` | 建議文字中的主題；省略時由外掛名稱轉換（`-` 改為空白，每段首字大寫） | 64 字元 |
  | `signals.cwd` | 工作目錄的 glob | 10 項，每項 256 字元 |
  | `signals.cli` | 命令名稱，完全相符 | 10 項，每項 64 字元 |
  | `signals.hosts` | 小寫主機名稱，不含協定、連接埠、路徑 | 20 項，每項 128 字元 |
  | `signals.filesRead` | 檔案路徑的 glob | 10 項，每項 256 字元 |
  | `signals.manifestDeps` | `{ "file", "pattern" }`，都是正規表示式 | 10 項，每個值 256 字元 |

- **FR-330-02 載入時的錯誤：**
  - 未知欄位、`relevance` 不是物件：忽略該部分，外掛照常可用。
  - 其他欄位錯誤：`marketplace add` 仍成功，安裝該外掛時 exit 1 並指出欄位。`hosts` 格式錯誤只忽略該項（照實測）。
  - 正規表示式使用 Rust `regex` 語法；`lookaround`、反向參照等不支援的寫法視為無效（**ommd 自訂**，CC 使用 JavaScript 語法）。
- **FR-330-03 `plugin validate`：** 結果同上表。每項指出 `plugins[<序號>].relevance…` 的路徑。

## 比對
- **FR-330-04：** 任一訊號符合即成立，只在本機比對，不送出任何資料，也不寫入日誌的一般層級。
  - `cwd`：比對絕對路徑；在 git repo 內另比對相對於 repo 根目錄的路徑。符合該目錄與其下所有目錄。不分大小寫，路徑分隔統一為 `/`。
  - `cli`：本會話每個 Bash 命令記錄一個名稱：略過開頭的變數設定與 `sudo` 後的第一個詞。`cd infra && terraform plan` 記為 `cd`。
  - `hosts`：Bash 命令中 `http://`、`https://` 網址的主機，不分大小寫。
  - `filesRead`：本會話讀取、寫入或編輯的檔案，以及自動載入的指示檔。不分大小寫。
  - `manifestDeps`：上述檔案中，路徑符合 `file`（不分大小寫）且內容符合 `pattern`（區分大小寫）。超過 512 KB 的檔案略過。
- **FR-330-05 適用條件：** 依 REQ-164 FR-164-18。條件不成立時不比對。已安裝的外掛不建議；被 managed 政策封鎖的外掛也不建議。

## 顯示
- **FR-330-06 啟動通知：** 互動模式啟動時 `cwd` 符合，顯示一行 `plugin suggestion: <外掛>@<marketplace> · /plugin`。位置依 REQ-207，不影響輸入。
- **FR-330-07 等待時的建議：** 等待模型回應時，在 spinner 下方顯示：
  ```
  Working with <topic>? Install the <外掛> plugin:
  /plugin install <外掛>@<marketplace>
  ```
  ommd 目前沒有等待時的提示列，本項只加入這一種，不含 CC 的其他內建提示。
- **FR-330-08 Discover：** 符合的外掛排在最前面，說明前加上一個原因。多個訊號符合時，依 `cli`、`hosts`、`cwd`、`filesRead`、`manifestDeps` 的順序取第一個，與條目的書寫順序無關。文字依序為 `suggested for <命令> commands`、`suggested for <主機>`、`suggested for this directory`、`suggested for <檔名>`、`suggested from <檔名>`。檔名不含目錄，顯示前依 NFR-330-01 處理。同一外掛只置頂一次，紀錄保存在使用者層。
- **FR-330-09 次數：** 同一外掛在 FR-330-06、07 合計每三個會話最多出現一次；合計出現兩次後，不再出現啟動通知。
- **FR-330-10 關閉：** 任一設定層的 `spinnerTipsEnabled` 為 `false` 時，不顯示 FR-330-06、07；FR-330-08 不受影響（R5）。
- **FR-330-11 限制：** `-p`、背景工作階段、`--output-format json`／`stream-json` 都不顯示。不得自動安裝，也不得把建議送進模型的內容。

# 非功能需求（NFR）
- NFR-330-01：marketplace 的內容不可信。`topic`、名稱與說明顯示前移除 ANSI 與控制字元並限制為一行。比對不得執行任何命令。
- NFR-330-02：每次工具呼叫後的比對在 100 個條目下不超過 5 ms；不為比對另外讀取檔案，只使用工具已讀取的內容。
- NFR-330-03：沒有設定 `pluginSuggestionMarketplaces` 時不建立任何紀錄。

# 驗收條件（AC）
**環境：** 隔離 HOME、本機 marketplace、stub、斷網；managed 設定使用隔離的 `/etc` 或測試專用路徑。

- AC-330-01（FR-01～03）：上方驗證表每一列各一次，結束碼相同，訊息含欄位路徑。`(?=x)` → 錯誤。
- AC-330-02（FR-02）：`topic` 65 字元 → `marketplace add` exit 0，`plugin install` 該外掛 exit 1，同一 marketplace 的其他外掛可安裝。未知欄位 → 可安裝。
- AC-330-03（FR-05、06、08、10）：R1～R11 → 結果與表格相同。
- AC-330-11（FR-08）：五種單一訊號、10 組兩兩組合，以及五種同時符合 → Discover 的文字依「顯示的原因」的表格與順序；含 `cwd` 的各組都有啟動通知。
- AC-330-04（FR-04 `cwd`）：repo 根目錄為 `/w/proj`。`infra`、`infra/`、`infra/**` 在 `/w/proj/infra/a` 都符合，在 `/w/proj` 都不符合；`proj` 在 `/w/proj` 不符合，`**/proj` 符合。
- AC-330-05（FR-04 `cli`）：`A=1 sudo terraform plan` 符合 `terraform`；`cd x && terraform plan`、`terraform-docs .` 不符合。
- AC-330-06（FR-04 其他）：`curl https://Registry.Terraform.io/x` 符合 `registry.terraform.io`；讀取 `a/B.TF` 符合 `**/*.tf`；讀取含 `"sdk":` 的 `package.json` 符合對應的 `manifestDeps`，600 KB 的同名檔案不符合。
- AC-330-07（FR-07）：只有 `cli` 訊號，`terraform` 執行後的下一輪，stub 延遲 5 秒 → 顯示 FR-330-07 的兩行；下一個會話不顯示。
- AC-330-08（FR-09）：連續啟動 8 個會話，`cwd` 都符合 → 啟動通知只在第 1、4 個會話出現。
- AC-330-09（FR-11）：R1 的條件以 `-p` 與 `stream-json` 執行 → stdout、stderr 沒有建議；stub 收到的請求不含 `plugin suggestion`、`topic` 的文字。
- AC-330-10（NFR-01）：`topic` 含 `\u001b[2J` 與換行 → 畫面沒有被清除，建議文字中沒有控制字元。

# 已裁決（PM 2026-12-24，全部照建議）
| 編號 | 問題 | 裁決 |
|---|---|---|
| OQ-1 | 正規表示式的語法差異（FR-330-02） | 採用 Rust `regex`。執行時間有上限，適合不可信的內容；差異由 `plugin validate` 指出 |
| OQ-2 | 是否同時加入 CC 的內建提示與 `spinnerTipsOverride` | 不在本項。與外掛無關，另立 REQ |

# 相依與建議
- 前置：SA-083（marketplace 與 `plugin validate`）、SA-164（managed 政策）。FR-330-08 另需 SA-304。
- 分兩批：① FR-330-01～03（驗證與載入）；② 其餘。
- 建議 P3、M，不綁版本。只有自建 marketplace 的單位會用到。
