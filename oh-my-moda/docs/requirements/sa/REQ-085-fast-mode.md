# 功能說明
Fast mode 以相同模型的不同 API 配置換取最高約 2.5× 的輸出速度，代價是更高的 token 單價。以 `/fast` 切換；僅支援特定模型（Fable 5.2、Opus 5.5、Opus 5 研究預覽），僅特定 provider（Anthropic API、Google Cloud Agent Platform）可用；訂閱方案下只能從 usage credits 支付。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/fast-mode（2026-12 擷取）：
- 切換：`/fast`（Space 切換、Enter 確認）；`/fast` 無參數時顯示目前開關狀態。切換後下一則訊息起生效；工作中的回合在下一次請求切換模型。{: .doc}
- 定價（Anthropic API）：Fable 5.2 $16/$80、Opus 5.5 $8/$40、Opus 5 $10/$50（每百萬 input/output token），全程 1M context 平價；首次於對話中開啟要以 fast mode 未快取 input 價重讀整個 context，故越早開啟越省。{: .doc}
- 支援模型：Fable 5.2（v2.1.321+）、Opus 5.5（v2.1.280+ 為預設）、Opus 5（research preview；Opus 4.8 已於 2026-10-30 棄用、2026-11-30 移除）。Opus 4.7 不支援。{: .doc}
- 可用性：Anthropic Console API；訂閱方案（Pro/Max/Ultra/Team/Enterprise）需先開啟 usage credits；Team/Enterprise 需 org Owner 開啟；僅限支援的 provider（非 Bedrock／Microsoft Foundry）；Agent Platform（Vertex）需 Fable 5.2 區域為 global/us/eu 且 v2.1.322+。{: .doc}
- 開啟時機行為：當前模型不支援且非 Opus 4.8 時，切換到 Opus；顯示「Fast mode ON」與 `↯` 圖示；`/fast off` 後留在當前模型。{: .doc}
- 持久化：Anthropic API 上互動會話開啟的 fast mode 預設跨會話保留（Fable 5.2 需在 Fable 5.2 上開啟才會保留）；`fastModePerSessionOptIn: true` 可改為每次會話須手動開啟；非互動 `-p` 下僅能搭配 `--settings '{"fastMode": true}'`，且不保存預設。{: .doc}
- 與模型切換互動：切到不支援模型（非 Opus 4.8）→ fast mode 關閉並提示；切到支援模型且偏好為 ON → 自動恢復；切到 Opus 4.8 → 請求被拒（不可用），需 `/fast off`。{: .doc}
- Rate limit：獨立的速率配額；觸發時自動降級為標準速（`↯` 變灰），cooldown 後自動恢復；額度用盡時以標準價重試、不 cooldown、顯示「Fast mode disabled · Out of usage credits」（非互動模式以 `notification` system 訊息發出）。{: .doc}
- 組織管控：`availableModels` allowlist、`fastMode: false`（managed settings）、`fastModePerSessionOptIn`、managed settings 部署、`CLAUDE_CODE_DISABLE_FAST_MODE=1`、`CLAUDE_CODE_SKIP_FAST_MODE_NETWORK_ERRORS`／`CLAUDE_CODE_SKIP_FAST_MODE_ORG_CHECK`（gateway/proxy 環境的可用性檢查繞過）。{: .doc}
- Fast mode 與 effort 等級正交：前者同模型換速度、後者改思考量；可並用。{: .doc}

# 使用者故事
作為互動式開發者，我想在趕進度時以更快速度換取更高單價，並在成本敏感時一鍵切回標準速；作為組織管理員，我想要能完全停用或限制 fast mode 以控管支出。

# 功能需求 (FR)
- FR-085-01：系統必須實作 `/fast`：Space 切換、Enter 確認、無參數顯示目前狀態；狀態變更顯示確認訊息與 `↯` 圖示。
- FR-085-02：fast mode 開啟且當前模型不支援時，必須自動切換至支援的預設模型（Anthropic API 為 Opus 系）並提示；不支援且無可切換目標時明確報錯不切換。
- FR-085-03：必須在使用者設定持久化 fast mode 偏好（Anthropic API 語義）；`fastModePerSessionOptIn: true` 時不得跨會話保留，且 `/fast` 僅限互動式會話（其他情境拒絕並提示）。
- FR-085-04：非互動模式（`-p`）僅接受 `--settings '{"fastMode": true}'`，且該次會話有效、不寫入預設；其他情況回報不可用。
- FR-085-05：rate limit 觸發時必須自動降級為標準速並繼續執行（不中斷回合），cooldown 結束自動恢復；額度用盡（out of usage credits）時以標準價重試並顯示停用通知（互動顯示訊息；stream-json 輸出 `system/notification`）。
- FR-085-06：模型切換（`/model`、`/config model=`）造成 fast mode 開/關時，必須顯示 ON/OFF 確認；切到不支援模型時自動關閉（Opus 4.8 除外：維持開啟但請求將被 API 拒絕，需 `/fast off`）。
- FR-085-07：必須支援組織層級管控：`fastMode` managed 設定、`fastModePerSessionOptIn`、`availableModels` allowlist、`CLAUDE_CODE_DISABLE_FAST_MODE=1` 環境變數；訊息須明確指出被組織停用。
- FR-085-08：成本資訊呈現：/usage 的快速模式花費依登入方式顯示於 usage credits（訂閱）或 API/Console 帳務；不得誤導為方案內含額度。（可與 REQ-081 對齊）

# 非功能需求 (NFR)
- NFR-085-01：fast mode 與標準速必須使用相同模型與品質；差異僅 latency 與單價。
- NFR-085-02：降級（fallback）不得遺失會話狀態或中斷正在進行的回合；使用者無感知中斷。
- NFR-085-03：availability check 失敗（網路/代理）時不得誤判為「組織停用」；僅在明確收到組織拒絕時才報告組織停用（對應 `CLAUDE_CODE_SKIP_FAST_MODE_*` 的語義）。

# 驗收條件（可測試）
- AC-085-01：支援模型下 `/fast` 開→圖示出現、下一則訊息以 fast 配置發送；再 `/fast` 關→圖示消失。
- AC-085-02：非支援模型（如 Opus 4.7）下 `/fast`：切至受支援 Opus 並顯示 ON；`/model` 切回 Opus 4.7 時 fast mode 自動關閉並提示。
- AC-085-03：`fastModePerSessionOptIn=true` 時，開新會話 fast mode 為 off；`-p` 模式未帶 `--settings` 時 `/fast` 回報不可用。
- AC-085-04：模擬 fast mode 429/rate limit：當前回合以標準速完成、`↯` 變灰、cooldown 後自動恢復。
- AC-085-05：模擬 out-of-usage-credits：以標準價完成請求、顯示「Out of usage credits」通知；stream-json 輸出含對應 `system/notification` 訊息。
- AC-085-06：managed settings 設 `fastMode: false` 後 `/fast on` 回覆「disabled by your organization」且不生效。
- AC-085-07：`CLAUDE_CODE_DISABLE_FAST_MODE=1` 時 `/fast` 回報停用。

# 相依
- REQ-013-model-selection（模型切換與 allowlist）。
- REQ-011-config-layers（`fastMode`／`fastModePerSessionOptIn` 設定讀取，含 managed settings）。
- REQ-081-usage-command（fast mode 花費的顯示位置）。
- REQ-029-model（Opus 4.x / Fable 5.2 啟用條件）、REQ-034-max-budget-usd（`--max-budget-usd` 計入 fast mode 費用）。
- REQ-076-statusline（狀態列可顯示 `↯`／fast_mode 欄位，已在 statusline JSON schema 中）。

# 建議里程碑
M3 — 依賴穩定的 provider 支援與計費鏈路；屬進階效能功能。

# 開放問題
- ommd 若以非 Anthropic provider（如 Mistral）運行，「fast mode」對應語義為何（更快的小模型？完全停用？）？需 lead 定方向後再定 FR。
- Agent Platform（Vertex）差異（`fastMode` 設定無效、需 `--settings` 注入）是否納入 M3 或另開 REQ？
- fast mode 的計費歸屬在 ommd 的 credit/限額模型中如何落地？
