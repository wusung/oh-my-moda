# D-336 第一階段：研究 Claude Code 的系統提示與工具說明（sa）

**來源：** 使用者 2026-12-30 指示（chat 轉達；原話「作法應該是 sa 去 study claude code 的 prompt，讓 omj 參考」）。
**負責：** sa。**審查：** lead。**後續：** swe 依本文件實作 D-336；文件經 lead 審查通過前 swe 不開工。

**Scope:** 只寫文件，不改程式碼。範圍是全部系統提示指引與各工具說明，不只減少模型呼叫那幾點。

## 產出

1. 新檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/STUDY-cc-prompt-guidance.md`。
2. 修訂 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-237-core-system-prompt.md`：補系統提示新增行為的條文與可測試的驗收條件，寫變更紀錄。工具說明的條文補在該工具既有的 REQ；找不到既有 REQ 就寫在 REQ-237。

## 來源規則

- 可用來源只有兩種：(A) 你自己執行中的 Claude Code session 看得到的系統提示與工具說明；(B) 官方公開文件（附 URL 與讀取日期）。
- 不拆解 Claude Code 安裝檔或 npm 套件，不引用第三方流傳的提示文字，不憑記憶補寫。
- 不整段抄錄原文。每項用自己的話寫摘要；來源 A 另附一小段原文關鍵字（10 個英文字以內）供 lead 核對。
- 看不到的寫「未見」，不要推測。例如你的 session 沒有待辦工具，就寫未見，改查官方文件。延後載入的工具先用 ToolSearch 載入說明再讀。
- 只記錄 Claude Code 通用內容。使用者的 CLAUDE.md、記憶、專案規則、hook 訊息、email 與路徑都不屬於 Claude Code 提示，不可寫進文件。

## 文件格式

- 開頭：來源、讀取日期、Claude Code 版本（`claude --version` 的輸出）、ommd 的 commit。
- 第 1 部分「系統提示」：依主題分節，至少包含身分與語氣、回應長度與格式、主動性與確認、工具使用（平行呼叫、專用工具優先、結果處理）、程式碼修改慣例、任務管理、git／PR、安全界限、如實回報結果、環境資訊、子代理、長對話與摘要。
- 第 2 部分「工具說明」：ommd 每個內建工具一節（read、write、edit、bash、glob、grep、webfetch、todowrite、Agent、SendMessage、skill、memory、enter／exit plan mode、enter／exit worktree、structured output、MCP 資源工具；以程式碼實際登記的清單為準）。
- 兩部分都用同一種表格，每列一項指引：

  | 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
  |---|---|---|---|---|---|

  - 編號：系統提示用 `P-01` 起，工具用 `T-<工具>-01` 起。
  - 判定只有四種：`採用`、`已有`、`不適用`（寫理由，例如 ommd 沒有該功能）、`另案`（需要改程式邏輯，寫明對應的任務或 REQ）。
  - 建議改法要是可以直接放進程式的完整英文句子，用自己的寫法；不含內部單號。
- 結尾：與 ommd 既有文字互相矛盾的項目清單；建議實作順序（影響最大的在前）。

## 已知事項（不必重查，但要納入）

- 舊研究 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/STUDY-cc-system-prompt.md`（2026-12-12）可以沿用段落架構；它的「ommd 現況」已過時，要以目前 main 重查。
- lead 已整理的省呼叫要點 a～e、c2 在 `/home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-fewer-model-calls-lead.md`，必須包含在新文件；你的結論不同時以你查到的來源為準並註明。
- ommd 提示文字的位置：`crates/oh-my-moda-agent/src/core_system_prompt.rs`、`crates/oh-my-moda-agent/src/tool/*.rs` 的 `description()` 與 `input_schema`；另查環境資訊、子代理、輸出風格在哪裡加入提示。
- `core_system_prompt.rs` 目前把 `(REQ-237)`、`(REQ-241)` 送給模型，列為要移除的項目。

## Steps（每步寫：tool＋絕對路徑＋動作＋證據）

1. Read 本單、舊研究、REQ-237、lead 設計單；在 Reply 寫 `**Received：**`（附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h`）。
2. Bash `rg -n 'fn description' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-agent/src/tool`，列出全部工具，逐一 Read 說明文字。
3. 逐項讀你 session 內的系統提示與工具說明，寫第 1 部分；寫完先在 Reply 記項目數。
4. 寫第 2 部分，每完成 4 個工具存檔一次。
5. 以 WebFetch 讀官方文件補「未見」的項目（至少 tools-reference、how-claude-code-works、sub-agents）。
6. 修訂 REQ-237 與相關 REQ。
7. 自查：每列六欄都有內容；檔案:行號以 `rg` 抽查 10 列；文件內沒有 CLAUDE.md 或專案規則的內容。貼出指令與輸出。
8. 只 commit 自己改的檔（`git -C /home/ubuntu/Workspace/oh-my-moda add <明列檔案>`，不用 `-A`），在 Reply 寫 `**Done：**`、commit hash、各判定的數量，再用 herdr 通知 lead 審查。

## Reply

