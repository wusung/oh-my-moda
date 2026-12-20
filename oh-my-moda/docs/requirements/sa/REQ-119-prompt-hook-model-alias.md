# 功能描述
prompt 型 hook 的 `model` 欄位必須接受模型別名（如 `haiku`、`sonnet`），解析規則與主會話的 `--model` 別名一致；使用者無需為 hook 指定完整 model ID。

# Claude Code 行為（含來源）
- Claude Code 2.1.330（2026-11-20）changelog（Changed 節），原文：
  - "Changed prompt hooks to accept model aliases such as `haiku` or `sonnet` in their `model` field"
- 來源：`https://code.claude.com/docs/en/changelog`（2026-12-05 取得）。
- prompt 型 hook：以 LLM 提示詞評估 hook 決策（而非執行外部命令）；其 `model` 欄位選擇用於評估的模型。
- 相關既有需求：REQ-004-hooks（hooks 系統）、REQ-030-hooks（hooks 與系統提示詞自訂）、REQ-117-trust-prompt-settings-provenance（hook 來源可見性）。

# 使用者故事
作為設定 hooks 的使用者，我希望 prompt hook 的 `model` 直接寫 `haiku` 或 `sonnet` 而非完整 model ID，如此在模型版本輪替（如 Sonnet 4.5 → 5.5）時我的 hook 設定不需修改即跟隨別名更新。

# 功能需求 (FR)
- FR-119-01：prompt hook 的 `model` 欄位必須接受與主會話一致的模型別名（至少 `haiku`、`sonnet`、`opus`；確切集合依實作的別名表）。
- FR-119-02：別名解析後的實際模型，必須與同一環境下主會話使用同一別名時得到的模型一致（同一 provider、同一 mapping）。
- FR-119-03：`model` 欄位留空時的預設行為維持既有行為（預設模型由實作定義，本 REQ 不變更）。
- FR-119-04：無法解析的別名或不可用模型，必須在 hook 載入時（而非執行時）產生可定位的錯誤（指出檔案、hook 識別與該值），且不得靜默回退到其他模型。
- FR-119-05：hook `model` 接受別名不得改變 hook 的其餘設定語義（matcher、timeout、onFailure 等）。
- FR-119-06：`--model` 或 settings 中可用模型清單（`availableModels` 類限制）若存在，hook 的別名解析同樣受該清單約束；被清單排除的別名必須報錯而非靜默改用其他模型。

# 非功能需求
- NFR-119-01：別名解析為純本地查表，不得為解析別名發起額外網路請求。
- NFR-119-02：文件必須列出支援的別名及其當前對應（標註會隨版本變動）。

# 驗收條件（可測試）
- AC-119-01：prompt hook 設定 `model: "haiku"`，hook 以該別名對應的模型執行（以 stub/mock 或 debug log 中的 model 欄位驗證）。
- AC-119-02：`model: "sonnet"` 與主會話 `--model sonnet` 解析出相同模型。
- AC-119-03：`model: "not-a-model"` 於載入時報錯，錯誤訊息含檔案路徑與該值；hook 不註冊且不靜默用預設模型執行。
- AC-119-04：`availableModels` 僅允許 `sonnet` 時，`model: "opus"` 的 hook 載入失敗並提示被清單排除。
- AC-119-05：未設定 `model` 的 hook 行為與本變更前一致。

# 相依
- REQ-004-hooks（hooks 載入與註冊流程）
- REQ-030-hooks（hooks 與系統提示詞自訂）
- REQ-119 為別名解析面的補充；主會話別名解析邏輯為前置依賴。

# 建議里程碑
M2 — 隨 hooks 系統一併交付；改動面小。

# 開放問題
- changelog 未列出完整支援的別名集合，也未說明別名對應的模型版本由何處決定（內建表 vs. provider 別名）；實作前需對照官方文件或實測確認。
- 別名是否區分大小寫、是否容忍空白，未述明。
- 別名跨 provider（如 Bedrock／Foundry 上的 `sonnet`）的解析差異（如 2.1.332 所述 `sonnet` 在 Bedrock 停在 Sonnet 4.5、Agent Platform／Foundry 對應 5.5）是否原樣繼承主會話規則，未述明——本 REQ 之 FR-119-02 假設繼承。
- oh-my-moda 是否已有 prompt 型 hooks（相對於 command/http hooks）需先確認；若無，本 REQ 與 prompt hook 本體一併排程。（已確認：無；prompt hook 本體見 REQ-288-prompt-hook.md（SA-306），本 REQ 依賴 REQ-288，2026-12-20）
