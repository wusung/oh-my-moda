# 功能說明
Effort level 控制模型的自適應推理強度：low/medium/high/xhigh/max（外加設定層級的 `ultracode`）。可用 `/effort`（滑桿或 `/effort <level>`）、`--effort` 旗標、`CLAUDE_CODE_EFFORT_LEVEL` 環境變數、settings 的 `effortLevel`／per-model `modelSettings`、以及 skill/subagent frontmatter 的 `effort:` 設定。僅部分模型支援。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/model-config（2026-12 擷取）：
- 層級與預設：`low`（僅手動）、`medium`（Fable 5.2、Opus 5.5、Sonnet 5.5、Haiku 5.5 預設）、`high`（Opus 4.6–5、Sonnet 4.6–5 預設，其他支援模型的預設）、`xhigh`（Opus 4.7 預設）、`max`（僅手動，一次性超難題）。{: .doc}
- 設定途徑與優先序（先者優先）：1) `CLAUDE_CODE_EFFORT_LEVEL` 環境變數；2) 使用者 session 內選擇（/effort）；3) `--effort` CLI 旗標；4) settings（`effortLevel` 或 per-model `modelSettings.<model>.effortLevel`）；5) 模型預設。{: .doc}
- `/effort` 無參數開啟滑桿；`s` 僅本會話生效，`Enter` 存為預設；`--effort <level>` 設整個會話；`/effort` 為目前各層選取的 UI 入口。{: .doc}
- 支援模型：Fable 系列、Opus 5.5／Opus 4.6–5、Sonnet 5.5／4.6–5、Haiku 5.5。其餘模型不支援 effort。{: .doc}
- 與延伸思考（extended thinking）正交：Fable/Opus 5.5/Sonnet 5.5/Haiku 5.5 恆開思考（Effort 控制「多少」，不控制「開關」）；舊模型可用 Alt+T/Option+T 或 `MAX_THINKING_TOKENS` 開關。{: .doc}
- `ultracode`：Claude Code 設定（非模型層級），啟用 dynamic workflows，預設以 `xhigh` 執行；設定方式 `/effort ultracode`、`--effort ultracode`、`"ultracode": true`。{: .doc}
- 非支援模型上設定 effort 無效（不報錯）。{: .doc}

# 使用者故事
作為開發者，我希望用一個旋鈕控制模型每次回應的推理深度——淺層快答用 low、預設 general 用 medium、難題加大力度——並能按專案/模型設定預設值。

# 功能需求 (FR)
- FR-086-01：系統必須支援 effort 層級 `low|medium|high|xhigh|max`，並依模型決定可用性與預設（Fable/Opus 5.5/Sonnet 5.5/Haiku 5.5→medium；Opus 4.6–5、Sonnet 4.6–5→high；Opus 4.7→xhigh）。
- FR-086-02：系統必須實作 `/effort`（無參數→滑桿 UI；`/effort <level>` 直接設定；`s`＝本會話、`Enter`＝存為預設）。
- FR-086-03：系統必須支援 `--effort <level>` CLI 旗標、`CLAUDE_CODE_EFFORT_LEVEL` 環境變數、settings 的 `effortLevel`（全域）與 `modelSettings.<model>.effortLevel`（per-model 覆蓋）。
- FR-086-04：優先序必須為 環境變數 > 會話內選擇 > `--effort` > settings > 模型預設（與文件一致），並在 `/status` 或等價位置可查目前生效值及其來源。
- FR-086-05：不支援 effort 的模型必須忽略 effort 設定且不報錯；切換到不支援的模型時，UI 顯示 effort 不適用。
- FR-086-06：skill/subagent frontmatter 的 `effort:` 必須覆蓋會話層級 effort（限該次 subagent 執行期間）。
- FR-086-07：`ultracode` 必須作為獨立設定（非第六個模型層級），`/effort ultracode`、`--effort ultracode`、`"ultracode": true` 三種入口皆生效且以 xhigh 執行（除非另行覆寫）。

# 非功能需求 (NFR)
- NFR-086-01：effort 切換不得重啟會話或中斷進行中的請求；下一則請求起生效。
- NFR-086-02：effort 不得改變工具權限或安全行為；僅影響推理 token 預算與延遲/成本。
- NFR-086-03：per-model 設定的鍵名必須與模型 ID 完全一致，否則略過並於 debug 輸出警告。

# 驗收條件（可測試）
- AC-086-01：`claude --effort low` 啟動後 `/effort` 顯示 low；`/effort high` 後立即生效於下一則回應。
- AC-086-02：`CLAUDE_CODE_EFFORT_LEVEL=max` 覆蓋 settings 的 `effortLevel: "low"`（驗證優先序）。
- AC-086-03：settings 設 `modelSettings.claude-opus-4-7.effortLevel="low"`，切換至 Opus 4.7 後顯示 low；切至不支援模型（如 Haiku 3.x）不報錯且 effort 標示不適用。
- AC-086-04：skill frontmatter `effort: max` 的子代理執行時其請求以 max 送出，主會話 effort 不變。
- AC-086-05：`--effort ultracode` 後狀態顯示 ultracode，且實際以 xhigh 送出。

# 相依
- REQ-013-model-selection / REQ-029-model（模型選擇與 modelSettings）。
- REQ-013-tool-allowlist（subagent frontmatter 解析）。
- REQ-076-statusline（`effort.level` 欄位，可展示目前 effort）。
- REQ-011-config-layers（settings 讀取層級）。

# 建議里程碑
M2 — 與模型設定、statusline 同批；實作面小，主要是設定解析與 UI。

# 開放問題
- ommd 的 Mistral 後端是否有對應的 effort/推理強度參數？若無，`--effort` 對非 Anthropic provider 如何降級（忽略並警告？對應 temperature/top_p？需 lead 定案）。
- `ultracode` 與 dynamic workflows 的依賴關係（REQ-079 未涵蓋）是否需要獨立 REQ？
- per-model 預設（文件未明示全部模型的預設值矩陣）需要以實測為準。
