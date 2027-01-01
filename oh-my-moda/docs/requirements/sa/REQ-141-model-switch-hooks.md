# 功能說明
Claude Code 2.1.251 起新增 `PreModelSwitch` 與 `PostModelSwitch` 兩個 hook 事件，可阻擋（block）、要求確認（confirm）或註記（annotate）模型切換；同版本起，`SessionStart` 的 resume 路徑 hooks 會收到 session staleness（會話靜止狀態）與估計的 re-cache 成本。本 REQ 規範 ommd 對應的「模型切換 hooks」與「resume 時的 staleness／re-cache cost 傳遞」行為。

# Claude Code 行為（來源）
Claude Code changelog，2.1.251（2026-08-28），逐字原文（行內 code 的換行已正規化）：

> Added
> PreModelSwitch
> and
> PostModelSwitch
> hook events (block, confirm, or annotate a model switch);
> SessionStart
> resume hooks now receive session staleness and the estimated re-cache cost

【來源: https://code.claude.com/docs/en/changelog（2.1.251, 2026-08-28）】

補充脈絡（不改寫來源語意）：
- 來源只明示三件事：(1) 新增兩個 hook 事件 PreModelSwitch 與 PostModelSwitch；(2) 兩者（原文以整句涵蓋）可用於「block、confirm 或 annotate」模型切換；(3) SessionStart 的 resume 路徑 hooks 現在會收到 session staleness 與 estimated re-cache cost 兩項資訊。
- 來源未說明：觸發範圍（哪些切換算「model switch」——/model 手動切換、系統自動降級／fallback、effort 切換、服務端切換？）、兩事件的 payload schema、`block`／`confirm`／`annotate` 的回傳格式與優先序、多個 hooks 同時生效的合併規則、PostModelSwitch 的回傳是否能改變任何已生效的狀態、annotate 的呈現位置、SessionStart resume hooks 收到的 staleness 與 re-cache cost 的欄位名稱／單位／估算方式。這些列為開放問題，不自行發明。
- 來源未區分 PreModelSwitch 與 PostModelSwitch 各自支援哪些語義（block 在切換後無意義、annotate 在切換前是否有意義）；兩者的各自語義範圍列為開放問題。
- SessionStart 為既有 hook 事件（ommd 對應：REQ-004 hooks 家族、PARITY-claude-code.md 第 76 行所列 SessionStart/End）；本 REQ 只規範「resume 路徑下新增兩個欄位」的部分，不改寫 SessionStart 既有語義。
- 與 REQ-137（hook `onFailure: "block"`）同屬 hooks 語義家族；`block` 的失敗語義應與 REQ-137 一致，見 FR-141-07。

# 使用者故事
作為團隊的維運者／成本控管者，我希望在模型被切換（手動 `/model`、或系統自動切換）前後能執行檢查與記錄——例如成本／合規 gate（阻擋不允許的模型）、切換審計（記錄何時從哪個模型切到哪個），或對切換附加註記——並且在 resume 一個閒置已久的會話時，先看見 staleness 與重新快取的預估成本，而不是直接承擔未知的重建成本。

# 功能需求 (FR)
- FR-141-01：ommd 必須提供 `PreModelSwitch` hook 事件，於模型切換**生效前**觸發。哪些切換構成 model switch（觸發點清單）依開放問題裁決；未裁決前，至少須覆蓋使用者主動經 `/model` 的切換，不得以「僅實作 /model、其餘一概不觸發」作為實作完成標準。
- FR-141-02：`PreModelSwitch` hook 回傳 block 語義時，切換不得生效，且必須向使用者顯示可讀的原因；不得出現「hook 說阻擋但模型已切換」的狀態。
- FR-141-03：`PreModelSwitch` hook 回傳 confirm 語義時，切換在使用者明確同意後才生效；使用者拒絕或無回應（依開放問題裁決的預設）時切換不生效。
- FR-141-04：`PreModelSwitch`／`PostModelSwitch` hook 可回傳 annotate 語義：附加註記於該次切換的記錄／呈現中，不改變切換是否生效。
- FR-141-05：`PostModelSwitch` hook 於切換生效之後觸發，攜帶切換前後的模型資訊；其回傳不得改變已生效的切換（不得「事後 block」）。其失敗不得回滾切換。
- FR-141-06：以 resume 進入會話（resume 路徑，非全新開始）時，`SessionStart` hooks 必須收到兩項新資訊：session staleness（該會話自上次活動以來的靜止狀態）與 estimated re-cache cost（重新快取的預估成本）。欄位名稱、型別、單位依開放問題裁決；全新會話（非 resume）不帶這兩項，或明示不適用——不得以假值（如 0）靜默帶過。
- FR-141-07：`block` 型 hook 無法啟動、逾時、或以非預期退出碼結束時，比照 CC 實測：非 0／2 退出碼與無法解析的輸出放行（`onFailure: "block"` 時阻擋）；**`PreModelSwitch` 逾時一律阻擋**，不論有無 `onFailure`。
- FR-141-08：annotate 與 block／confirm 不得互相矛盾：同一 hook 回傳多義時以其明示優先序為準；無明示優先序時該次 hook 的輸出視為無效並記錄，不得猜測。

# 非功能需求
- NFR-141-01：模型切換的原子性：block 生效時，會話中不得殘留「新模型的 system prompt／設定已套用、舊模型仍回應」或反之的中間態；切換是全有或全無。
- NFR-141-02：hooks 的執行時間計入切換路徑時，必須有合理上限（沿用 hooks 一般逾時規則）；逾時依 FR-141-07 處理，不得無限期阻塞切換。
- NFR-141-03：annotate 內容長度受限（沿用 hooks 一般上限），不得無限制注入 transcript。
- NFR-141-04：staleness 與 re-cache cost 為估計值；呈現時必須標示為估計，不得呈現為精確帳單或承諾值。
- NFR-141-05：PreModelSwitch 的 block/confirm 不得繞過權限／政策系統中對同一模型選擇的既有禁止規則（兩者同時存在時，任一為拒絕即不得切換）。
- NFR-141-06（自 REQ-149 NFR-149-02 併入）：多個 hooks 同時生效時，執行順序與結果合併必須確定（同一設定重跑結果相同），規則寫入文件。
- NFR-141-07（自 REQ-149 NFR-149-01／03 併入）：hook 輸入至少含當前模型、目標模型、切換原因（觸發來源）；hook 執行不得顯著增加切換延遲（上限依 NFR-141-02）。

# 驗收條件（可測試）
- AC-141-01：設定一個 PreModelSwitch hook 回傳 block（帶原因）；使用者執行 `/model X` → 模型未切換；畫面顯示該原因；會話內前後兩次請求的回應模型一致。
- AC-141-02：PreModelSwitch hook 回傳 confirm；使用者同意 → 切換生效；使用者拒絕 → 未切換；二者皆有可觀測差異。
- AC-141-03：PreModelSwitch hook 回傳 annotate；切換照常生效；該次切換的記錄中可見該註記；hook 不生效的欄位（如切換結果）不受註記影響。
- AC-141-04：PostModelSwitch hook 於切換後觸發且收到切換前／後模型識別；hook 回傳 block 不會回滾已生效的切換（行為依開放問題裁決後驗證）。
- AC-141-05：以 `--resume` 進入一個閒置超過快取 TTL 的會話時，SessionStart hook 收到 staleness 與 estimated re-cache cost 兩項資訊（欄位依裁決）；以全新會話進入時，這兩項不存在或明示不適用。
- AC-141-06：PreModelSwitch hook 以退出碼 1 結束且未設 `onFailure` → 切換照常生效；設 `onFailure: "block"` → 阻擋且原因可見；退出碼 2 → 阻擋；逾時（未設 `onFailure`）→ 阻擋。
- AC-141-07：PreModelSwitch 與既有權限拒絕規則同時存在且皆拒絕 → 切換不生效（兩道 gate 任一拒絕即拒絕）。
- AC-141-08（自 REQ-149 AC-149-07 併入）：同時設定 PreModelSwitch 與 PostModelSwitch hook 各寫入時間戳記錄；`/model X` 後記錄順序為 PreModelSwitch → 模型切換生效 → PostModelSwitch，且 PreModelSwitch 收到的輸入含當前與目標模型。

# 開放問題（待確認，不自行決定）
- 觸發範圍：哪些模型切換觸發這兩個事件？僅使用者主動 `/model`？包含系統自動 fallback／降級（如 overload）？包含 effort 切換或快速模式切換？包含服務端 SSE 切換？
- `PreModelSwitch` 與 `PostModelSwitch` 各自支援哪些語義（block／confirm／annotate 的適用矩陣）？PostModelSwitch 的 annotate 呈現位置為何？
- block／confirm／annotate 的回傳格式（沿用 REQ-113／REQ-118 的 hook 輸出形態？exit code + stdout JSON？）與多個 hooks 同時生效的合併規則與優先序。
- staleness 的定義與單位（秒？分級？）、re-cache cost 的單位（token？美元？比例？）與估算方法；兩欄位的確定名稱。
- 非互動（`-p`）模式下 confirm 如何解析（自動拒絕？讀 stdin？預設值？）。
- 全新會話（非 resume）的 SessionStart 是否也帶這兩欄位（值為 0／不適用），或完全不帶。
- annotate 的呈現位置（transcript？通知列？狀態列？）與長度上限。
- 與 REQ-137 `onFailure: "block"` 的一致性覆蓋範圍；PostModelSwitch 是否也適用 onFailure。
- 與 REQ-124（-p auto mode）、REQ-128（denyInsteadOfPrompting）的互動：`-p` 下的 confirm。
- agent teams／subagents 內部的模型切換是否觸發（若觸發，annotate 呈現於哪個會話）。
- SessionStart 目前 ommd 僅列於 PARITY 為「BOOT-3（Pending）」的整體 hooks 範圍；本 REQ 依賴的 SessionStart 實作範圍以 BOOT-3 裁決為準。
- （自 REQ-149 併入）PreModelSwitch hook 能否讀取並修改目標模型（而非只 block／confirm／annotate）？
- （自 REQ-149 併入）未設定任何 model switch hook 時是否有全域預設行為？

# 相依
- REQ-004-hooks.md（hooks 系統總體）、REQ-113-preskill-shell-command-hook.md（hook 事件家族先例與輸出形態）
- REQ-118-managed-hooks-load-failure-warning.md、REQ-119-prompt-hook-model-alias.md（hook 輸出／prompt 家族）
- REQ-137-hook-onfailure-block.md（block 語義的失敗路徑對齊）
- REQ-124-print-auto-mode-unchecked-action.md、REQ-128-deny-instead-of-prompting.md（`-p` 與拒絕語義）
- REQ-013-model-selection.md／REQ-029（模型選擇表面，若有）、REQ-010-session-resume.md（SessionStart resume 路徑，若有）

# 建議里程碑
M3 — 依賴 hooks 基礎（BOOT-3）與權限 gate；與 REQ-137／REQ-124／REQ-128 同批或相鄰批次實作較合理；實際排程由 PM 依 backlog 決定。

# 變更紀錄
- 2026-12-20：REQ-149-model-switch-hooks.md 併入本 REQ（PM 2026-12-20；本 REQ 為正本，backlog SA-150 引用）。搬入 REQ-149 獨有條文：NFR-141-06（多 hook 確定性順序）、NFR-141-07（hook 輸入含當前／目標模型與原因、延遲）、AC-141-08（Pre → 切換 → Post 順序），以及兩則開放問題。REQ-149 AC-149-02（PostModelSwitch 可阻擋）與本 REQ FR-141-05 衝突，不搬入，以 FR-141-05 為準。

# CC 2.1.358 實測（SA-150；sa 2027-01-01，`docs/architecture/SA-150/`）

bwrap 斷網、loopback stub；`-p`（含 stream-json `set_model`）與 tmux TUI。本節回答開放問題中已測到的部分。

## Payload

`from_model`、`to_model`、`requested_model`（使用者輸入原字串，例 `sonnet`）、`source`、`context_tokens`、`prompt_cache_warm`、`cache_ttl`（`5m`）、`estimated_cache_write_usd`、`pricing`（`catalog`）。Pre、Post 相同。

| 路徑 | 觸發 | `source` |
|---|---|---|
| `/model <名>`（TUI、`-p`） | Pre＋Post | `command` |
| stream-json `set_model` | Pre＋Post | `sdk` |
| `--continue` 不帶 `--model`、還原成會話的模型 | **只有 Post** | `resume` |
| `--continue --model <另一個>`、啟動時 `--model` | 不觸發 | — |
| `--fallback-model` 因連續 529 切換 | **不觸發**（Pre deny 也擋不住） | — |
| 切到目前同一模型（全名或別名） | 不觸發 | — |

- matcher 比對 `to_model`（全名或 regex）；別名 `sonnet`、`from_model`、`source` 值都不命中。空字串、`*` 命中。
- `if` 非空 → 該 hook 永不執行（非工具事件，同 REQ-004）。

## Pre 決策

| hook 結果 | 切換 |
|---|---|
| exit 2；`permissionDecision: deny`；`decision: "block"`；逾時 | 阻擋（`Model switch to X was blocked by a PreModelSwitch hook: <理由>`） |
| `ask` | TUI 開「A PreModelSwitch hook asked you to confirm」＋理由，選項 `1. Yes, switch to X`（預設游標）／`2. No, go back`；Esc → `Kept model as …`。`-p` 與 `set_model`：阻擋（`-p` 訊息附 `(run /model interactively to confirm)`） |
| `allow`、`continue:false`、exit 1、壞 JSON、純文字、`updatedInput` | 放行（`updatedInput` 不生效） |
| `systemMessage` | 顯示為通知；`additionalContext` 未出現在下一請求 |

- 多個 hook：deny > ask > allow（與登記順序無關）。
- `-p` 被阻擋時結束碼 0。
- 執行中顯示 `Running PreModelSwitch hooks… (esc to cancel)`；Esc 或 Ctrl+C → `Model switch cancelled`。
- 快取仍熱時，`/model` 另有內建「Switch model?」確認（與 hook 無關）；hook `ask` 時顯示 hook 版本。

## Post

不能阻擋（`decision: "block"`、`continue:false`、逾時皆不回滾）；`hookSpecificOutput.additionalContext` 出現在下一請求；`systemMessage` 顯示為 `PostModelSwitch:<模型> says: …`。

## SessionStart（resume／fork）

`source: "resume"`／`"fork"` 附 `seconds_since_last_response`、`context_tokens`、`prompt_cache_likely_expired`、`estimated_cache_write_usd`；`source: "startup"` 不帶這四欄。

## 未測

safeguard 切換、agent 定義模型、effort／快速模式、`cache_ttl` 其他值、沒有任何回應的會話 resume（缺值形態）、TUI `/model` 選單選另一模型。
