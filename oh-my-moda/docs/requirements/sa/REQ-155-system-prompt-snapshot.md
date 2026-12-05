# 功能描述
系統提示（system prompt）在會話生命週期內的**記錄／重建**行為，以及**跨使用者 prompt-cache 重用**的旗標對齊：

1. `--system-prompt-snapshot <on|off>`：控制會話是否沿用「首次請求時記錄的系統提示」，或每次請求重建。
2. `--exclude-dynamic-system-prompt-sections`：把每位使用者／每台機器不同的動態段落（cwd、環境資訊、memory paths、git status、auto-memory 位置）移出 system prompt、併入第一則 user message，使相同任務在不同使用者／機器上的 system prompt 前綴一致，提升 prompt-cache 重用。

本 REQ 取代（並修正）REQ-030-hooks.md 中對 `--system-prompt-snapshot` 的錯誤描述（該文將其寫成「以 `<id>` 載入先前儲存的快照」，與 CC 實際語意不符；正確語意見下文「來源」）。REQ-030 的修正屬 PM 裁決事項，本文僅列出。

# 來源（使用者原話與佐證）
`claude --help`（v2.1.337，2026-12-05 讀取）逐字：

> `--exclude-dynamic-system-prompt-sections`
>     Move per-machine sections (cwd, env info, memory paths, git status) from the system prompt into the first user message. Improves cross-user prompt-cache reuse. Only applies with the default system prompt (ignored with --system-prompt). (default: false)
> `--system-prompt-snapshot <on|off>`
>     Record the system prompt once per conversation and reuse it verbatim on every request and resume. on (the default, except under --bare outside cloud and background sessions): the prompt is rendered on the conversation's first request — a --system-prompt or --append-system-prompt included — sent, and recorded; every later request and resume sends the record as-is, even when a later launch passes different text, until the conversation is compacted. off: never record; the prompt is rendered fresh every request (for iterating on prompt text). (choices: "on", "off")

Claude Code CLI reference（https://code.claude.com/docs/en/cli-reference ，2026-12-05 讀取）逐字：

> | `--system-prompt-snapshot` | Pass `off` to rebuild the system prompt on every request instead of reusing the prompt recorded on the conversation's first request, for example while you iterate on `--append-system-prompt` text across `--continue` runs. Requires Claude Code v2.1.257 or later | `claude --system-prompt-snapshot off` |
>
> | `--exclude-dynamic-system-prompt-sections` | Move per-user context, such as the auto memory location, out of the system prompt and into the first user message. Improves prompt-cache reuse across different users and machines running the same task. Only applies with the default system prompt; ignored when `--system-prompt` or `--system-prompt-file` is set. Use with `-p` for scripted, multi-user workloads | `claude -p --exclude-dynamic-system-prompt-sections "query"` |
>
> 「System prompt flags in resumed conversations」節：By default, Claude Code builds the system prompt once, on a conversation's first request, with the text from any system prompt flags applied, and records it in the session. Until the conversation is compacted, every later request uses that recorded prompt, including after you return to the conversation with `--resume` or `--continue`. If you pass different system prompt flag text, or none, on that later launch, it takes effect once the conversation is compacted or when you start a new conversation. Outside of cloud sessions, if you start Claude Code in bare mode by passing `--bare` or setting `CLAUDE_CODE_SIMPLE=1`, recording stays off unless you pass `--system-prompt-snapshot on`. Before v2.1.268, sessions that don't fetch feature flags, including sessions on Amazon Bedrock, Google Cloud's Agent Platform, and Microsoft Foundry, rebuilt the prompt on every request and `--system-prompt-snapshot` had no effect. To rebuild the prompt on every request instead, pass `--system-prompt-snapshot off`. Before v2.1.265, passing any of the system prompt flags also turned recording off unless you passed `--system-prompt-snapshot on`.

相關：`__SYSTEM_PROMPT_DYNAMIC_BOUNDARY__`（v2.1.275+，自訂 prompt 中的 cache breakpoint 標記；本 REQ 不涵蓋，列開放問題）。

# 使用者故事
作為以 `-p` 在多台機器／多位使用者上跑相同腳本的開發者，我希望 system prompt 的穩定前綴能跨機器一致，使 API 端的 prompt cache 命中率最大化，降低延遲與成本；並且希望迭代 system prompt 時有明確開關控制「沿用紀錄」還是「每次重建」，而不是靠猜測。

# 功能需求 (FR)

## A. 現行行為（ommd，2026-12-05 實測）
- ommd 於每次 `Agent::run` 依 `agent_type_block` + CLAUDE.md 階層 + `system_prompt_append` 建構 system prompt；無快照機制、無 `--system-prompt-snapshot`、無 `--exclude-dynamic-system-prompt-sections`；也無 Anthropic prompt-cache（`cache_control`）使用紀錄（crates 內無 cache_control 命中）。
- resume（`--continue`／`--resume`）依 REQ-010 重建訊息序列；system prompt 由當次啟動參數重建，與首次請求無一致性保證。

## B. `--system-prompt-snapshot <on|off>`
- FR-155-01：ommd 必須接受 `--system-prompt-snapshot <on|off>`（choices 僅 `on`、`off`）。未給旗標時等同 `on`，但 `--bare`（`CLAUDE_CODE_SIMPLE=1`）會話預設 `off`，除非顯式 `on`。
- FR-155-02：`on`：會話**首次 API 請求**時建構 system prompt（套用當時的 `--system-prompt`／`--append-system-prompt`／預設模板），將完整文本記錄於 session；該會話後續每個請求與 resume 後的請求都沿用該記錄，即使後續啟動傳入不同旗標文本，直到會話被 compact。compaction 後依當次啟動參數重建並重新記錄。
- FR-155-03：`off`：每次請求皆重建 system prompt；resume 時採用當次啟動所給旗標（用於迭代 prompt 文案）。
- FR-155-04：快照記錄隨 session 狀態持久化，`--resume`／`--continue` 可取回；快照內容視為會話資料（與對話紀錄同等敏感度），不得另行外傳或寫入額外日誌。
- FR-155-05：旗標變更不影響已存在會話中「已記錄」的快照，除非發生 compaction（與 CC 行為一致）。

## C. `--exclude-dynamic-system-prompt-sections`
- FR-155-06：給定此旗標時，ommd 必須把下列每機段落自 system prompt 移除，改附於第一則 user message（順序與內容語意不變）：cwd、平台／os 環境資訊、memory paths、git status（含分支／dirty 標記）、auto-memory 位置。
- FR-155-07：此旗標僅作用於**預設 system prompt**；`--system-prompt` 或 `--system-prompt-file` 設定時忽略之（stderr 提示一次，不報錯）。
- FR-155-08：兩旗標正交：`-p --exclude-dynamic-system-prompt-sections` 產生的首則 user message 由兩部分串接（原 user 輸入＋動態段落，或反之；順序由實作決定但須文件化），且 system prompt 前綴在不同機器上對同一 repo 狀態一致（快照 on 時更嚴格一致）。
- FR-155-09：文件化跨使用者 cache 重用的前提與限制：provider 端須啟用 prompt caching 且前綴逐字節一致；旗標只移除「已知 per-user 段落」，不保證其他不特定段落（如時間戳）不破壞前綴——ommd 不得在 system prompt 注入易變值（如當前時間），否則本 FR 無法成立（現況需查證 agent 模板是否含時間戳，見 OQ-3）。

## D. 文件與一致性
- FR-155-10：`--help`、`--help --verbose`、使用者文件須記錄兩旗標的預設值、優先序（FR-155-01/03/07）與 compaction 邊界（FR-155-02）。
- FR-155-11：REQ-030 中 `--system-prompt-snapshot <id>` 之描述與「`--system-prompt` > `--append-system-prompt` > `--system-prompt-snapshot`」優先序為錯誤資訊；PM 裁決修訂方式（修訂 REQ-030 或於本 REQ 以勘誤附錄取代）。本 FR 無實作義務，僅要求勘誤落地。
- FR-155-12：debug 模式（`--debug`）下記錄「snapshot reused / rebuilt」與 exclude 生效與否，供 AC 驗證。

# 非功能需求
- NFR-155-01：`--system-prompt-snapshot off` 的重建開銷 = 一次字串建構，O(prompt size)；不得增加網路往返。
- NFR-155-02：快照儲存大小上限：單一會話 system prompt 記錄 ≤ 256 KiB；超限時 `off` 降級並 stderr 警告（不靜默截斷）。
- NFR-155-03：不記錄使用者未要求保存的秘密：快照即 system prompt 原文（可能含 `--append-system-prompt` 內容），其儲存位置與 session 其他內容一致（既有 session store），不得另寫獨立明文檔。
- NFR-155-04：向後相容：未給任一旗標時，行為 = `snapshot on`（非 bare），與 CC 預設一致；既有會話升級後可 resume。

# 驗收條件（可測試）
- AC-155-01：建立會話 A（`--append-system-prompt "MARKER_A"`）→ `ommd --print`（即 `claude -p` 等價）執行首輪；`--resume A --append-system-prompt "MARKER_B" -p "q"` 後，debug log 顯示 system prompt 仍含 MARKER_A、不含 MARKER_B（snapshot 沿用）。
- AC-155-02：同上但加 `--system-prompt-snapshot off` → debug log 顯示每請求重建，system prompt 含 MARKER_B。
- AC-155-03：`--system-prompt-snapshot off` 連續兩次 resume，第二次以 `--append-system-prompt "MARKER_C"` → 生效（MARKER_C 出現）。
- AC-155-04：`--bare` 未給旗標 → debug log 顯示 rebuild（snapshot off 預設）；`--bare --system-prompt-snapshot on` → 首次請求後 resume 沿用記錄。
- AC-155-05：compaction 後（以注入小上下文預算或測試 hook 觸發）→ prompt 以當次啟動參數重建並重新記錄（debug log 可見）。
- AC-155-06：`--exclude-dynamic-system-prompt-sections`：捕獲送出之 system prompt，確認不含 cwd 路徑／git status 字串／auto-memory 路徑；同一資訊出現於第一則 user message。
- AC-155-07：同旗標 + `--system-prompt "X"` → 旗標被忽略（stderr 提示），system prompt == "X"。
- AC-155-08：跨兩個不同 cwd 對同一 repo 執行，`--exclude-dynamic-system-prompt-sections` 下 system prompt 前綴逐字節一致（測試直接比對請求 body 之 system 欄位）。
- AC-155-09：`--help` 輸出含兩旗標及其預設值與 Choices。

# 開放問題（不自行裁決）
- OQ-1：ommd 是否同步引入 Anthropic prompt caching（`cache_control` breakpoints）？本 REQ 只做旗標與 prompt 結構對齊；無 caching 時 `exclude-dynamic` 的效益僅限「未來啟用 caching 時前綴穩定」。需 PM/Lead 裁決是否另立 REQ 引入 cache_control（涉及計費計量與 usage 統計呈現，見 usage 類 REQ）。
- OQ-2：REQ-030 錯誤描述的修訂方式（原地修 vs 勘誤附錄）與 REQ-030 其餘 FR 的效力（FR-030-03/04 作廢？）——PM 裁決。
- OQ-3：ommd 現行 agent 模板是否注入易變值（時間戳、隨機 session id）？若有，須先移除或移入動態段，排除清單以實碼為準，需實作時查證。
- OQ-4：`__SYSTEM_PROMPT_DYNAMIC_BOUNDARY__`（CC v2.1.275+ 自訂 prompt 的 cache breakpoint 標記）是否列入 ommd？建議暫不跟進，待有 prompt caching 需求再議。
- OQ-5：bare 模式預設 `off` 是否會破壞 ommd 現行「resume 沿用相同 prompt」的隱含假設；若 ommd 現況本來就不記錄快照，本 REQ 等於新增能力，預設值選擇需 PM 確認。

# 相依
- REQ-030-hooks.md（勘誤對象）、REQ-021-bare.md（bare 語意）、REQ-010-session-resume.md（resume/compaction 語意）、REQ-031-io-format.md（請求格式出入口）、REQ-029-model.md、REQ-012-non-interactive.md（`-p` 入口）。
- 來源：`claude --help`（v2.1.337）、cli-reference（2026-12-05 讀取）。

# 建議里程碑
M3 — 依賴 resume/compaction 語意穩定與（可選）prompt-cache 決策；不影響 M2 權限模型主線。實際排程由 PM 決定。
