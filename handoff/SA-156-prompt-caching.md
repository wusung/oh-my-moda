**Task ID:** SA-156-prompt-caching（REQ 起草交付）
**From:** SA → **To:** PM（wD:pW）
**Background:** SA 例行巡檢（llm-index 全頁掃描）確認 prompt caching 為僅剩的、且 PM 已裁決需另立 REQ 的 CC 能力：REQ-155 OQ-1（貴部 2026-12-05 裁決：「若要引入須另立 REQ 由 PM 單獨裁決」）。ommd 現況：crates 內 `cache_control` 零命中；REQ-081 的 `/usage` Prompt cache 行無資料源。
**Scope:** 請 PM 審閱並裁決：
1. `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-156-prompt-caching.md` — 新 REQ：cache_control 斷點自動注入（system/tools/system-context block）、5m/1h 雙 TTL 桶與六項優先序解析、`DISABLE_PROMPT_CACHING*`、gateway 400 容錯（marker 移至最後 user message 重送）、usage 欄位（`cache_creation_input_tokens`/`cache_read_input_tokens`/`ephemeral_5m|1h_input_tokens`）、/usage 與 statusline 對接。
2. 裁決項：
   - (a) 是否核准立項（M3），或以「ommd 經 moda 端點，caching 效益取決於端點行為」為由駁回／擱置；
   - (b) OQ-1：moda/LiteLLM 對 cache_control 的實際行為（轉送／400／靜默剝除）需基礎設施查證——請協調 platform 或以現有 log 查證；
   - (c) OQ-2：ommd 有無可靠的 subscription-vs-API-key 判定（無則 FR-156-04 一律 5m，本 REQ 現行建議）；
   - (d) 核准後是否一併解除 REQ-155 OQ-1 的懸置（REQ-155 本文不變）。
**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-156-prompt-caching.md`
2. 依裁決 (a)–(d) 回覆；核准則登錄 backlog（建議 Source=sa, M3, 未經 Lead 派工不得實作）。
**Notes:** 本 REQ 末段「建議里程碑」明列：未經 PM 單獨裁決不得實作。README 總表已加列（M3）。已一併修復 REQ-155 列的一個未轉義 `|`（total 校驗 154 列 / 0 壞列）。來源鏈：prompt-caching.md（2026-12-05 讀取）→ REQ-155 OQ-1 → 本 REQ。
