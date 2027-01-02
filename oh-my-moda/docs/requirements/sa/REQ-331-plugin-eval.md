# REQ-331：以測試案例評估外掛（`ommd plugin eval`）

**狀態：** 已採用（PM 2026-12-24，668f8432b）。**任務：** 第 0 批 D-263；第 1 批起 SA-380。
**來源：** https://code.claude.com/docs/en/plugin-evals （2026-12-24 擷取，全文）、CC 2.1.357 `plugin eval --help`。實測：CC 2.1.357、ommd 0.10.0-rc.6，隔離 HOME、假金鑰、斷網、本機 stub。
**相關：** REQ-063（`plugin` 命令，NFR-063-03）、REQ-044（`--plugin-dir`）、REQ-073（沙箱）、REQ-293（資料夾信任）、REQ-291（Skill 工具）、D-131（標準技能目錄）。

# 功能描述
外掛作者以一組案例檢查外掛的效果。每個案例有一則提示與一個以上的評分條件；ommd 在隔離環境中執行案例、評分，並與沒有外掛的結果比較，讓作者知道外掛是否有幫助，也能在 CI 中擋下退步。

# 使用者故事
- 我修改技能的 `description` 後執行 `ommd plugin eval .`，知道模型是否更常選用這個技能。
- CI 執行同一組案例，分數低於門檻時失敗，並保存 JSON 結果。

# 現況
**ommd 目前的 `plugin eval`、`plugin test` 沒有實際功能，卻回傳成功：**
- `ommd plugin eval ./nope`：印出路徑不存在，**exit 0**。
- `ommd plugin eval .`（標準結構的外掛）：印出驗證失敗，**exit 0**。
- 驗證通過時印出 `In a full implementation, this command would: …`，exit 0，不執行任何案例（`crates/oh-my-moda-cli/src/commands/plugin/eval.rs`；`test.rs` 相同）。
- `--json`、`--runs`、`init --bare` 都是不認得的引數。

用在 CI 時會永遠通過，因此列為第 0 批，優先修正。

# Claude Code 行為（實測）
輸出在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/patrol-1224b/out/e-*.txt`，測試程式為 `h/e.py`。stub 的回覆固定為 `DONE-TEXT`。除另註明外，都加上 `--trust-plugin --no-publish --runs 1`。

| # | 情況 | 結果 |
|---|---|---|
| E1 | 一個案例，`regex` 相符 | exit 0；有外掛、沒有外掛各執行一次；表格有 `WITH`、`W/OUT`、`Δ` |
| E2 | `--ablation none`，沒有 `--runs` | 執行 3 次；表格為 `SCORE`、`PASS%` |
| E3 | 兩個條件，一個不符 | 分數 0.50，exit 1；加 `--threshold 0.5` → exit 0 |
| E4 | 相符的條件 `weight: 3`，另一個 1 | 分數 0.75 |
| E5 | `--json` | stdout 只有一份 JSON，沒有進度；`tool_used: Skill` 為 `scored: false`、`withOnly: true`，只列在 `with` |
| E6 | 未信任的目錄，沒有終端或加 `--json` | exit 1，不執行，訊息指向 `--trust-plugin` |
| E7 | 沒有案例；`--case zzz` 沒有相符 | exit 1，說明尋找的位置或過濾條件 |
| E8 | 目標不存在 | exit 1 |
| E9 | 三個案例：一個有未知欄位、一個沒有評分條件、一個正確 | 正確的照常執行；另兩個說明原因；exit 1 |
| E10 | `--max-cost-usd 0.0001`，兩個案例 | 第一個執行完，第二個不執行；exit 2，標示 partial |
| E11 | `--threshold 2`、`--runs 0`、`--json out.txt`、`--eval-dir ../x` | exit 1，各自說明原因，不執行 |
| E12 | 案例要求 `Write`，沒有授權 | 進度列出 `not granted: Write`；執行時沒有該工具 |
| E13 | 評分條件需要的工具沒有授權 | 執行前警告該條件不可能通過 |
| E14 | 案例的 `env` 有 `FOO` | 該次執行 0 分，說明只接受 `EVAL_*` |
| E15 | 端點回應 400，`--threshold 0` | 0 分、不評分；仍 exit 1 |
| E16 | `llm` 評分 | 呼叫三次，過半數通過才算通過 |
| E17 | 目錄沒有 manifest | 照常執行，只有一組，說明沒有找到外掛 |
| E18 | `init --bare first-case` | 建立 `prompt.md`、`graders/criteria.md`；已存在、名稱含 `/` 或 `..` → exit 1 |
| E19 | `init`，沒有終端 | exit 1，建議提供名稱 |

結果寫入 `evals/results/<時間>/aggregate-result.json` 與 `report.html`。

# 功能需求（FR）
## 第 0 批：不得假裝成功
- **FR-331-01：** 功能完成前，`plugin eval` 與 `plugin test` 一律 exit 1，stderr 說明尚未支援並建議 `ommd plugin validate`；不得印出 `In a full implementation`。`--help` 的說明同步加註。
- **FR-331-02：** `plugin test` 在 CC 是執行 mod 的測試。ommd 沒有 mod，維持 FR-331-01 的結果，直到另有需求。
- **FR-331-20 其他沒有實際功能的外掛命令（PM 擴大，D-263）：**
  - `plugin configure`、`plugin restore-set-aside`、`plugin tag`：目前完全沒有實際作用，已安裝的外掛也顯示找不到。因此不查詢外掛，一律 exit 1，stderr 說明尚未支援，不得說找不到外掛。
  - `plugin update`：是否已安裝以安裝紀錄為準，不看載入清單。
    - 指定名稱：git 來源照現行方式更新。已安裝但不是 git 來源 → exit 1，說明這種來源尚未支援更新、版本沒有改變。沒有安裝 → exit 1，說明沒有安裝。
    - 不帶名稱：更新 git 來源，並列出沒有更新的外掛與原因。沒有更新失敗時 exit 0，否則 exit 1；來源不支援更新不算失敗。
    - marketplace 來源的更新屬 SA-324。
  - `plugin prune`：說明沒有可移除的項目，exit 0，不得宣稱已清理。ommd 不會自動安裝相依外掛。**SA-144 合入後本條的 prune 由 REQ-135 取代（PM 2027-01-01）：** 移除由相依帶入且已無人列出的外掛；沒有可移除的項目時維持上述行為。
  - `marketplace` 的假實作由 SA-083 處理。

## 第 1 批：執行、評分與 CI
- **FR-331-03 命令：** `ommd plugin eval [目標] [選項]`，移除現有的 `--target`、`--options`。目標可為外掛目錄、單一 `prompt.md`、已安裝外掛的 `名稱` 或 `名稱@marketplace`；省略時為目前目錄。
  - 已安裝的外掛：結果寫在目前目錄的 `evals/results/`；其他寫在外掛的目錄。
- **FR-331-04 案例：** `evals/` 下含 `prompt.md` 的目錄，可用不是案例的目錄分組。`plugin.json` 的 `experimental.evals` 或 `--eval-dir` 可改用其他相對目錄，不得為絕對路徑或含 `..`。
  - `prompt.md` 的本文原樣送出，不展開 `@路徑`。欄位：`schema_version`、`name`、`description`、`tags`、`plugins`、`runs`（1～50，預設 3）、`expected_outcome`、`model`、`max_turns`（預設 10，最大 200）、`timeout_seconds`（預設 300，最大 3600）、`allowed_tools`、`disallowed_tools`、`append_system_prompt`、`env`。
  - 未知欄位、沒有評分條件：該案例載入失敗，其他案例照常執行，最後 exit 1（E9）。
- **FR-331-05 評分條件：** `graders/<名稱>.md`，共同欄位 `type`、`weight`（正數，預設 1）、`arm`（`with-only`、`both`）。本批支援：

  | 類型 | 通過條件 |
  |---|---|
  | `regex` | `pattern` 在 `target` 中出現；`match` 可為 `not_contains`、`count:N`；`flags` |
  | `tool_used` | `tool` 的呼叫次數在 `min`（預設 1）與 `max` 之間，可用 `input_match` 比對 JSON 輸入 |
  | `tool_order` | 第一個符合 `before` 的呼叫早於第一個符合 `after` 的呼叫 |
  | `file_exists` | 有案例執行中新建的檔案符合 `path`；`exists: false` 相反 |

  - `target`：`last_message`（預設）、`trace`（每行一則 JSON 訊息）、`files`（新建檔案的清單）、`{ source: file, path }`（檔案內容）。
  - 正規表示式使用 Rust `regex` 語法，不支援的寫法使案例載入失敗並指出條件（**ommd 自訂**）。
  - 還沒支援的類型（`llm`、`baseline`）：該案例載入失敗並說明，不得略過或視為通過。
- **FR-331-06 分數：** 一次執行的分數是通過條件的權重除以全部權重；案例分數是各次平均；達到 `--threshold`（0～1，預設 1.0）才通過。
- **FR-331-07 對照組：** 找到外掛時，每個案例另以相同次數在沒有外掛的情況下執行，並顯示 `Δ`。`--ablation none` 只執行一組。
  - 兩組執行時，`tool_used` 且 `tool: Skill`，以及 `arm: with-only` 的條件不計分，標示 `scored: false`。`arm: both` 強制計分。全部條件都被排除時照常計分。
  - `Δ` 不影響結束碼。
- **FR-331-08 隔離：** 每次執行使用新的 ommd `-p` 子行程，以及暫存的 HOME、設定目錄與空的工作目錄。
  - 不載入使用者與專案的設定、指示檔、技能、hook、MCP、記憶與其他外掛；managed 的限制照常適用。
  - 環境變數只傳入：`PATH`、語系、代理與憑證設定、選擇與驗證模型供應商所需的變數、`EVAL_*`。案例的 `env` 只接受 `EVAL_[A-Z0-9_]*`（E14）。
  - 金鑰依 D-116 的規則，不傳給外掛的 hook、MCP 與 Bash。
  - 模型不得讀取案例目錄。關閉 repo 的 git hook、憑證程式等由 git 設定啟動的程式；git 早於 2.31 時 exit 1。
  - 結束後刪除暫存目錄；`--keep-temp` 保留並印出路徑。中斷時結束所有子行程。
- **FR-331-09 工具：** 不詢問權限。`allowed_tools` 只能預先允許唯讀工具（`Read`、`Glob`、`Grep`、`Skill`、`Agent`、`TodoWrite` 與工作清單工具）；其他工具須由執行者以 `--allow-tools` 授權，否則從該次執行移除並列出（E12）。`--disallow-tools` 移除內建工具。外掛技能的 `allowed-tools` 不得增加權限。
  - 授權 Bash 時必須在 OS 沙箱內執行：只能寫入工作目錄，讀不到真實 HOME，網路只開放 `WebFetch(domain:…)` 授權的網域。沒有可用的沙箱時該次執行失敗，不得改為直接執行。
  - 評分條件需要的工具沒有授權時，執行前警告（E13）。
- **FR-331-10 信任：** 外掛的 hook 與程式以使用者身分執行。目錄未信任時詢問 `Trust this plugin directory?`；沒有終端或使用 `--json` 時 exit 1（E6）。`--trust-plugin` 只略過本次詢問，不寫入信任紀錄。已安裝的外掛不詢問。信任紀錄與 REQ-293 共用。
- **FR-331-11 選項：** `--runs`、`--case <glob>`、`--tag`、`--model`、`--threshold`、`--ablation`、`--allow-tools`、`--disallow-tools`、`--trust-plugin`、`--eval-dir`、`--output-dir`、`--keep-temp`、`--json [路徑]`、`--verbose`。值無效時 exit 1，不執行（E11）。`--no-publish` 接受但沒有作用。
- **FR-331-12 輸出：** stderr 顯示每次執行的分數與每個條件的結果；stdout 顯示摘要表。`aggregate-result.json` 與 `--json` 內容相同，欄位名稱與結構照 E5，`schemaVersion: 1`；版本欄位為 `ommdVersion`，另保留 `claudeVersion: null`。
- **FR-331-13 結束碼：**

  | 碼 | 意義 |
  |---|---|
  | 0 | 全部案例達到門檻，沒有其他失敗 |
  | 1 | 分數不足、案例載入失敗、沒有案例、未信任、選項無效、執行因 API 錯誤結束（不論門檻，E15）、JSON 寫入失敗 |
  | 2 | 部分結果：達到費用上限或認證失敗；JSON 的 `partial` 為 `true` 並有 `partialReason` |
  | 130、143 | 中斷、被終止；仍寫入部分結果 |

- **FR-331-14 `init --bare <名稱>`：** 建立 E18 的兩個檔案，不執行、不覆寫。名稱只能使用英數字、`.`、`_`、`-`。沒有 `--bare` 時，在第 3 批完成前 exit 1 並建議使用 `--bare`。

## 第 2 批：模型評分與報告
- **FR-331-15：** `llm`（三次投票，至少兩次通過）、`baseline`；`--judge-model`，預設為背景工作使用的模型。評分模型的輸入包含不可信的輸出，評分請求不提供任何工具。
- **FR-331-16：** `case.yaml` 與 `context.scaffold_script`（只有加上 `--scaffold` 才執行，120 秒，最少的環境變數）、`context.history_file`、`context.add_dirs`。
- **FR-331-17：** `report.html`（單一檔案、不連外，內容須跳脫 HTML）、`--report`；`-j`（1～8，預設 1）；`--max-cost-usd`。

## 第 3 批：MCP 替身與互動建立
- **FR-331-18：** `evals/mocks/` 的 MCP 替身、`expect`、`_server.md`、`_tools.json`、重播、`--mocks`、`--allow-real-servers`。第 1、2 批期間，外掛的 MCP 伺服器一律不啟動，並在進度中列出。
- **FR-331-19：** 互動式 `init`。

第 2、3 批派工前由 sa 依文件補齊細節與 AC。

# 非功能需求（NFR）
- NFR-331-01：結果檔、終端輸出與暫存目錄不含金鑰。
- NFR-331-02：外掛與模型的輸出顯示到終端前移除控制字元。
- NFR-331-03：usage.md 說明每個案例預設執行 6 次模型工作、隔離不能防範惡意外掛，以及 CI 範例。

# 驗收條件（AC）
**環境：** 隔離 HOME、假金鑰、斷網、本機 stub（回覆固定，並可依序回傳工具呼叫）。外掛使用標準結構 `skills/<名>/SKILL.md`。

**第 0 批**
- AC-331-01（FR-01、02）：`plugin eval`、`plugin test` 對正確的外掛、不存在的路徑、網址 → 都是 exit 1，stderr 說明尚未支援；輸出沒有 `full implementation`。第 1 批合入後，`plugin eval` 的部分由 AC-331-02 起取代。
- AC-331-14（FR-20）：各命令的輸出都沒有 `full implementation`。
  - `configure`、`restore-set-aside`、`tag`，對已安裝與未安裝的外掛各一次 → exit 1，stderr 說明尚未支援，沒有「找不到外掛」的文字。
  - `prune`，有安裝外掛與沒有外掛各一次 → exit 0，說明沒有可移除的項目，沒有宣稱已清理。
  - `update`：git 來源（本機 git 伺服器有新版本）→ exit 0，`plugin list` 顯示新版本；本機路徑來源 → exit 1，說明尚未支援，版本與檔案不變；`nope` → exit 1，說明沒有安裝。
  - 不帶名稱，同時安裝 git 來源與本機路徑來源 → 前者更新，後者列出原因，exit 0；git 伺服器關閉 → exit 1，原版本仍可使用。

**第 1 批**
- AC-331-02（FR-03～07、12、13）：E1～E4、E7～E9、E11、E17 → 結束碼、分數、執行次數與表格相同。
- AC-331-03（FR-07、12）：E5 → stdout 可用 `jq` 解析，stderr 沒有進度；`tool_used: Skill` 的 `scored` 為 `false`。改為 `arm: both` → `true` 且兩組都有。
- AC-331-04（FR-05）：stub 依序呼叫 Write `out.txt`（內容 `hello`）、Bash；`--allow-tools Write Bash` → `file_exists`、`files`、檔案內容、`tool_used: Write`、`tool_order` 全部通過；`tool_used: Bash` 且 `min: 0, max: 0` 不通過。只修改既有檔案時 `file_exists` 不通過。
- AC-331-05（FR-05）：`type: llm`、`(?=x)` → 案例載入失敗，指出條件名稱，exit 1。
- AC-331-06（FR-08）：真實 HOME 位置放置指示檔、技能、hook、MCP 設定，各含獨特字串 → stub 收到的請求沒有這些字串，hook 沒有執行。shell 設 `FOO=1`、`EVAL_A=1` → 外掛的 hook 只看到後者，也看不到金鑰。
- AC-331-07（FR-08）：stub 要求 Read 案例的 `prompt.md` 與 `graders/*.md` → 拒絕。
- AC-331-08（FR-08）：執行中送出 SIGINT、SIGTERM → exit 130、143，有部分結果，沒有殘留的子行程與暫存目錄。
- AC-331-09（FR-09）：E12、E13。`--allow-tools Bash` 時，命令寫入工作目錄成功；寫入其他位置、讀取真實 HOME 的測試檔、連線 stub 以外的位址 → 失敗。沙箱不可用 → 該次執行失敗，命令沒有執行。
- AC-331-10（FR-10）：E6；加上 `--trust-plugin` → 執行，且再次執行不加時仍 exit 1。
- AC-331-11（FR-08、13）：E14、E15；端點回應 401 → exit 2，`partial: true`，`partialReason: "auth_failed"`。
- AC-331-12（FR-14）：E18、E19；既有檔案逐位元組不變。
- AC-331-13（NFR-01、02）：stub 回覆含 ANSI 清除畫面的序列 → 終端輸出沒有該序列；以假金鑰搜尋結果檔、stdout、stderr → 沒有。

# 已裁決（PM 2026-12-24，全部照建議）
| 編號 | 問題 | 裁決 |
|---|---|---|
| OQ-1 | 費用欄位 | 有價格資料時照算；沒有時 JSON 為 `null`、表格顯示 `—`。此時使用 `--max-cost-usd` 要 exit 1 並說明，不得當成沒有上限 |
| OQ-2 | `report.html` 發布到 claude.ai | 不做。ommd 沒有對應服務，`--publish-report` 為不認得的選項 |
| OQ-3 | JSON 的版本欄位（FR-331-12） | `ommdVersion` 加上 `claudeVersion: null`，既有腳本不會因缺欄位而失敗 |

# 相依與建議
- 第 0 批：D-263，沒有前置。
- 第 1 批：D-131、D-101（已合入 main，待 v0.11.0 部署）、D-103（Skill 工具）、REQ-293 的信任紀錄。建議 P3、L。
- 第 2 批等第 1 批；第 3 批另需 MCP 伺服器的會話支援。都為 P3，不綁版本。

# 未測
CC 的 `llm` 評分只觀察到不通過；`baseline`、`case.yaml`、`--scaffold`、MCP 替身、`-j`、互動式 `init`、授權 Bash 後的沙箱、macOS 都只依文件。
