# 功能說明

Claude Code 對 agentic loop 的回合（turn）上限語意：

- **print（`-p`／非互動）模式**：以 `--max-turns <n>` 限制 agentic turns；**預設無上限**。回合定義＝每次模型 ↔ 工具的迭代（tool-call turn）加上最後一則純文字 turn。達上限時輸出 `ResultMessage`，`subtype: "error_max_turns"`，**無**最終文字（`result` 缺省）；SDK 單次 `query()` 在達上限時拋出 `Reached maximum number of turns`；streaming input 下，被上限截斷而未處理的訊息留在佇列，開啟下一回合並各自擁有獨立上限。
- **互動模式**：無小型固定上限（無旗標、無預設值）；以人工 Ctrl-C 中斷為準。
- CC **沒有** `max_turns` 環境變數；上限只能由 `--max-turns` 旗標設定。

【來源: https://code.claude.com/docs/en/cli-reference（2026-12-05 讀取，`--max-turns` 條目："Limit the number of agentic turns (print mode only). No limit by default. With `--input-format stream-json`, a message still queued when the limit ends a turn stays queued and starts a new turn with its own limit"，例 `claude -p --max-turns 3 "query"`）；https://code.claude.com/docs/en/agent-sdk/agent-loop（2026-12-05 讀取，turn 定義、`error_max_turns`、無預設上限、無 wrap-up 收斂）】

omd 現況（缺口，即 D-019）：

- `crates/oh-my-moda-agent/src/loop_.rs`：`const DEFAULT_MAX_ITERATIONS: u32 = 10`（loop_.rs:59-60）；覆寫僅 `OMD_MAX_ITERATIONS` 環境變數（`parse_u32_env`，loop_.rs:79-83，含 `n >= 1` 驗證，無效值印 warning 退回預設 10）。
- 互動與 `-p` 共用同一個 `LoopGuard`；超限時列出 progress 後直接以 `Err("Agentic loop exceeded maximum iterations (N)...")` 終止（loop_.rs:815-824），**不觸發任何收斂**；`-p` 一般文字輸出為 `ommd: Agentic loop exceeded maximum iterations (10).`（issue wusung/oh-my-moda#2 即此路徑），json／stream-json 輸出 `subtype: "error_max_turns"`（`crates/oh-my-moda-cli/src/main.rs:2071-2081`）。
- 無 `--max-turns` 旗標；`--help` 未揭露上限機制。

使用者回報（issue wusung/oh-my-moda#2，2026-12-05）：互動模式問「這個目錄裡有哪些檔案？」、核准 10 次 bash 後 ommd 直接以超限訊息終止，**未輸出任何回答**（非決定性）。PM 已登錄 defect **D-019**（High，Source=defect）並裁決需 SA 撰寫本 REQ。

本 REQ 規格化 ommd 的回合上限語意，對齊 CC，並保留一項**有意偏離**（graceful wrap-up，見 FR-196-05）。

# 使用者故事

作為 ommd 使用者，我在互動模式下做多步驟任務時，不希望 ommd 因一個寫死的小上限（10）在工具呼叫途中無聲中斷、且不給任何回答；在 `-p` 自動化情境下，我希望 `--max-turns` 像 CC 一樣控制 agentic turns、預設不設上限、超限時有明確的錯誤契約與可用的收尾摘要——而不是只有「exceeded maximum iterations」。

# 功能需求 (FR)

- FR-196-01（`-p` 旗標）：`-p`／非互動模式新增 `--max-turns <n>`，`n` 為 ≥ 1 整數；語義為 agentic turns（模型↔工具迭代 + 最終文字 turn）之上限。**未設定時無上限**（對齊 CC）。旗標名必須為 `--max-turns`。
- FR-196-02（互動模式預設）：互動模式預設**不設小上限**；保留一個高的內建防呆上限 `DEFAULT_MAX_ITERATIONS_INTERACTIVE`（建議 **1000**，依據：正常互動 turn 數遠低於此；10 次會誤傷真實任務（D-019 實例）；1000 僅防失控迴圈，不構成互動體驗約束）。防呆上限值由 PM 裁決（OQ-1）。
- FR-196-03（超限行為）：達上限時，不得直接列進度終止；須先觸發 FR-196-05 的 wrap-up，再以明確的錯誤契約結束（FR-196-06）。`-p` 一般文字輸出 exit code 非 0；json／stream-json 輸出 `subtype: "error_max_turns"`（維持 main.rs 現有 subtype，不新增子型別）。
- FR-196-04（覆寫管道與優先序）：`--max-turns` 旗標 > 環境變數 `OMMD_MAX_ITERATIONS`（SA-184 改名後之正典名；過渡期相容讀取 `OMD_MAX_ITERATIONS`，見 REQ-184／SA-184）> 模式預設值（`-p`：無上限；互動：防呆上限）。`--help` 與超限錯誤訊息須同時揭露旗標名與環境變數名。env 值解析沿用 `parse_u32_env` 語義（≥1 整數；無效值印 warning 並退回預設）。
- FR-196-05（graceful wrap-up，有意偏離 CC）：達上限且模型尚未產出最終回答時，loop 須先注入一則收斂指令（要求模型：總結已完成項目、未完成項目、建議下一步），讓模型產出**一則**收尾訊息後才結束。此收尾訊息即最終輸出（`-p` 文字模式列印之；json／stream-json 模式作為 `result` 欄位內容）。CC 無此步驟（直接 `error_max_turns` 且無 result），ommd 為有意偏離，記入 Parity 附錄。收尾 turn 的計數歸屬與「收尾 turn 仍呼叫工具」的處置見 OQ-2（Lead 裁決）。
- FR-196-06（錯誤訊息契約）：超限訊息須包含：達上限的實際值、旗標名 `--max-turns`、環境變數名 `OMMD_MAX_ITERATIONS`、優先序說明，以及 wrap-up 摘要（FR-196-05）。一般文字模式走 stderr（`ommd: ...` 前綴維持）；json／stream-json 模式 `subtype: "error_max_turns"`，`result` 為 wrap-up 文字（非空）。`--help` 必須列出 `--max-turns` 及兩個環境變數名。
- FR-196-07（向後相容，未設任何上限時的 `-p` 變更）：(a) 預設由 10 改為**無上限**（行為變更，須於 release notes／文件明列）；(b) 錯誤訊息文字改變（改為 FR-196-06 格式）；(c) 互動模式預設由 10 改為防呆上限（FR-196-02）；(d) `OMD_MAX_ITERATIONS` 過渡期仍可讀（SA-184 完成後處置見 OQ-5）。
- FR-196-08（no-progress 偵測不變）：`DEFAULT_NO_PROGRESS_LIMIT`（連續 3 次相同工具呼叫中止）行為不變，不受本 REQ 影響；wrap-up 在此路徑後仍應執行（即 no-progress 中止亦先收斂再結束），除非 Lead 裁決排除（OQ-2）。
- FR-196-09（`--max-turns` 於互動模式）：CC 為 print-only。ommd 預設**拒絕**互動模式使用 `--max-turns`（明確錯誤訊息，exit 2），或改為設定互動防呆上限——擇一，OQ-4 裁決。
- FR-196-10（stream-json 佇列訊息）：`--input-format stream-json` 下，上限截斷時未處理的佇列訊息保留至下一 turn（各自獨立上限），對齊 CC 語意（僅在 stream-json 實作時生效；ommd 現行 stream-json 輸入支援度見 SA 調查，不足則記入 OQ）。

# 非功能需求

- NFR-196-01：不引入新網路依賴、不更動權限系統（permission prompt 行為不變）。
- NFR-196-02：loop 終止語意（FR-196-03/05/08）為本 REQ 唯一行為變更面；其餘終止條件（stop hook、no-progress、模型自然結束）路徑不變。
- NFR-196-03：wrap-up 注入僅在達上限時發生一次；不得遞迴觸發第二次 wrap-up（wrap-up turn 無論結果，皆直接結束）。
- NFR-196-04：`--help` 與錯誤訊息為使用者可見介面，須與實作同步（測試涵蓋）。

# 非目標（本 REQ 不做）

- 不改動 permission／auto mode／沙箱行為。
- 不引入 CC 的 `--max-turns` 以外的新旗標（如 `--max-budget-usd`）；預算上限另案。
- 不處理 D-020（read_line UTF-8）、D-022（session UUID）。
- 不改動 `error_during_execution` 等其他 subtype 的語意。
- 不實作 CC `--input-format stream-json` 佇列訊息的完整重投遞（FR-196-10 為語意規格；若現行未支援則列 OQ，不強制本 REQ 實作）。

# 驗收條件（可測試）

- AC-196-01（互動不早退）：PTY 驅動互動 session，以 mock model server 注入需 15+ 工具回合才能完成的任務；ommd 完成任務並輸出最終回答，全程不出現 `maximum iterations` 字樣。
- AC-196-02（`-p --max-turns 3` 超限契約）：`ommd -p --max-turns 3 "<多步驟任務>"` → exit code 非 0；一般文字模式 stderr 含 `--max-turns` 與 `OMMD_MAX_ITERATIONS`；json／stream-json 模式 `subtype == "error_max_turns"` 且 `result` 非空。
- AC-196-03（wrap-up 非空）：`-p --max-turns 1 "<多步驟任務>"` → 最終輸出（文字模式 stdout 或 json `result`）包含模型收尾訊息，非空、且涵蓋「已完成／未完成／下一步」語意（以關鍵詞或人工判定驗證）。
- AC-196-04（env 覆寫）：`OMMD_MAX_ITERATIONS=2 ommd -p "<多步驟任務>"` → 第 2 回合後停止且滿足 AC-196-03 契約。
- AC-196-05（旗標優先於 env）：`OMMD_MAX_ITERATIONS=2 ommd -p --max-turns 5 "<多步驟任務>"` → 以 5 回合為上限（第 2 回合不中止）。
- AC-196-06（-p 無預設上限）：未設任何上限時，mock 13 步任務 `-p` 可完整完成（不再於第 10 回合中止）。
- AC-196-07（互動防呆上限）：互動模式預設上限生效（以 mock 注入 `DEFAULT_MAX_ITERATIONS_INTERACTIVE + 1` 個工具回合 → 觸發 wrap-up 並結束）；數值依 OQ-1 裁決。
- AC-196-08（`--help`）：`ommd --help` 列出 `--max-turns`，說明含 `OMMD_MAX_ITERATIONS` 與優先序（旗標 > env > 預設）。
- AC-196-09（互動旗標）：`ommd --max-turns 3`（無 `-p`）→ 依 OQ-4 裁決：預設拒絕（exit 2＋明確訊息）或接受為互動防呆上限；實作須與裁決一致。
- AC-196-10（no-progress 不變）：mock 連續 3 次相同工具呼叫 → 仍觸發 no-progress 中止（且按 OQ-2 裁決決定是否先 wrap-up）。
- AC-196-11（錯誤訊息契約）：超限訊息同時含「達到上限的數值」「`--max-turns`」「`OMMD_MAX_ITERATIONS`」三要素（grep 驗證）。
- AC-196-12（向後相容記錄）：release notes／文件列明 (a) `-p` 預設 10→無上限、(b) 互動 10→防呆上限、(c) 錯誤訊息格式變更、(d) `OMD_MAX_ITERATIONS` 過渡期地位。

# 開放問題

- OQ-1【PM】：互動防呆上限值。建議 1000（依據見 FR-196-02）。替代：跟隨 CC 完全無上限（不設防呆）——Lead 已否決（保留高防呆上限），僅列備。
- OQ-2【Lead】：wrap-up 細節三件：(a) 收斂指令注入方式（system 尾端追加 vs user 訊息）；(b) wrap-up turn 是否計入 `--max-turns`（建議計入，避免 off-by-one；或對齊 CC「上限僅限 agentic turn」語義而不計——Lead 裁決）；(c) wrap-up turn 模型仍呼叫工具時：建議忽略該次工具呼叫、以無工具的文字回應為最終輸出並記錄 warning；no-progress 中止路徑是否也走 wrap-up（建議一律走）。
- OQ-3【Lead】：stream-json `error_max_turns` 之 `result` 攜帶 wrap-up 文字（ommd 有意偏離 CC：CC 無 result）；確認不破壞現有消費者（`sa012_error_max_turns` 測試需同步更新斷言）。
- OQ-4【PM/Lead】：`--max-turns` 是否允許互動模式使用。建議拒絕（CC print-only）＋明確錯誤訊息；或接受為互動防呆上限（對齊 `--max-turns` 直覺）。需 PM 拍板產品語義。
- OQ-5【PM/Lead】：`OMD_MAX_ITERATIONS` 過渡期處置：SA-184 完成後保留為後備（棄用 warning）或直接移除。建議保留＋warning（沿用 REQ-184 雙名過渡慣例）。
- OQ-6【PM】：`-p` 預設無上限後，CI 無人看管情境可能失控燒 token；是否僅以文件建議 CI 一律顯式設 `--max-turns`（不改程式行為）。建議：文件建議，不改程式。

# 相依

- REQ-184／SA-184（env 命名統一，`OMMD_MAX_ITERATIONS` 生效前提；**實作排在 SA-184 之後**，避免雙頭改名）、D-019（defect，Source=defect，PM 已登錄）、D-005（LoopGuard 原始規格）、SA-012（stream-json 輸出協定，`error_max_turns` subtype）、REQ-016／REQ-013（若 OQ-4 裁決互動支援旗標則涉旗標解析）。
- 程式碼：`crates/oh-my-moda-agent/src/loop_.rs`（`DEFAULT_MAX_ITERATIONS`、`max_iterations()`、`LoopGuard`、超限路徑）、`crates/oh-my-moda-cli/src/main.rs`（旗標解析、`--help`、`-p` 錯誤路徑與 `error_max_turns` 輸出）、`crates/oh-my-moda-cli/tests/sa012_output_format.rs`（`sa012_error_max_turns` 測試斷言更新）。
- 與 D-020（read_line UTF-8）、D-022（session UUID）無交互，明確排除。

# 建議里程碑

待 PM 裁決（建議：隨 D-019 defect 修復案，排在 SA-184 之後；不獨立佔里程碑）。本 REQ 為規格，不構成實作授權；派工由 Lead 決定。

# Parity 附錄（Claude Code vs ommd，本 REQ 落地後）

| 面向 | Claude Code | ommd（本 REQ） | 備註 |
|---|---|---|---|
| `-p` 預設上限 | 無上限 | 無上限 | 對齊 |
| `--max-turns` 旗標 | print-only；無預設 | print-only（OQ-4）；無預設 | 旗標名一致 |
| 互動模式上限 | 無（Ctrl-C 中斷） | 高防呆上限（預設 1000，OQ-1） | **有意偏離**：防無人看管失控；不影響互動體驗 |
| 超限輸出（文字模式） | `Reached maximum number of turns`（SDK 例外）／`-p` 見 cli-reference | wrap-up 收尾訊息＋非零 exit＋明示旗標與 env | **有意偏離**（Lead 裁決 #4） |
| 超限輸出（json/stream-json） | `subtype=error_max_turns`，無 `result` | `subtype=error_max_turns`，`result`=wrap-up 非空 | 偏離，OQ-3 確認 |
| Wrap-up 收斂 | 無 | 有（FR-196-05） | Lead 裁決有意新增 |
| 上限環境變數 | 無（CC 無 env） | `OMMD_MAX_ITERATIONS`（過渡 `OMD_MAX_ITERATIONS`） | ommd 擴充（相容既有部署） |
| 上限作用域 | 每 agentic turn（不含最終文字 turn） | wrap-up turn 計入 `--max-turns`（Lead OQ-2(b)） | **有意偏離**：見下列「剛好 N 回合」 |
| 任務剛好需要 N 回合（`--max-turns N`，N-1 個工具回合＋最終文字） | 第 N 回合為最終文字 → `success`，exit 0 | 第 N 回合被 wrap-up 佔用，模型無機會回最終文字 → `subtype=error_max_turns`，exit 1 | **有意偏離**（Lead OQ-2(b) 的副作用；PM 2026-12-20 判定不計 FAIL，依據 `docs/acceptance/SA-196.md` 疑點 C）。實測：`--max-turns 3`＋2 步任務 → 2 次工具＋1 次 wrap-up，`error_max_turns`。需要確保完成時把上限設為 N+1 |
| `--max-turns 1` 收尾 | 無 wrap-up | 不送 wrap-up 請求給模型，收尾為 ommd **本地摘要**（非 FR-196-05 所寫「模型產出收尾訊息」） | **有意偏離**（OQ-2(b) 下的折衷：上限 1 時已無回合可給模型收尾；依據 `docs/acceptance/SA-196.md` 疑點 D，已載於 `docs/usage.md`） |
| stream-json 佇列訊息 | 保留至下一 turn（各自上限） | FR-196-10 規格化 | 實作視現有 stream-json 支援度 |
| no-progress 偵測 | 無對應公開行為 | 連續 3 次相同工具呼叫中止（D-005，不變） | ommd 既有強化，保留 |

# 變更紀錄

- 2026-12-05：初版。來源：Lead 交接單 handoff/D-019-req-sa.md；defect D-019（issue wusung/oh-my-moda#2，2026-12-05 使用者回報）；CC 行為依 code.claude.com/docs/en/cli-reference（`--max-turns` 條目，2026-12-05 讀取）與 code.claude.com/docs/en/agent-sdk/agent-loop（turn 定義、`error_max_turns`、無預設上限、無 wrap-up，2026-12-05 讀取）；ommd 現況依 `loop_.rs`（`DEFAULT_MAX_ITERATIONS`、`parse_u32_env`、LoopGuard、超限路徑）、`main.rs`（`error_max_turns` 於 `-p` 錯誤路徑輸出）、`sa012_output_format.rs`（`sa012_error_max_turns` 測試）實查。
- 2026-12-20：依 PM（SA-196 驗收 PASS，8ce188dfc）於 Parity 附錄明列兩項有意偏離：wrap-up 計入 `--max-turns`（剛好 N 回合任務 ommd 為 `error_max_turns`、CC 為 success）與 `--max-turns 1` 本地摘要收尾；「上限作用域」列由「對齊」更正為有意偏離。依據 `docs/acceptance/SA-196.md` 疑點 C／D。
