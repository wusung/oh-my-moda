# 功能說明
當 ommd 拒絕某個工具呼叫時（權限閘 deny、使用者於提示拒絕、PreToolUse hook 拒絕、非互動 `-p` 預設 deny），`--output-format json` 與 `--output-format stream-json` 的消費端（wrapper、CI、下游 agent）必須能以機器可讀的結構化方式取得「哪些工具呼叫被拒、以何種理由、針對哪個 tool_use」，而不是僅靠 `is_error: true` 的 tool_result 內人類可讀文字（如 `Permission denied (deny) for tool Bash: …`、`Hook denied tool …`）做字串比對。

# 背景與動機
- probe-88f02b2 S3（N4，2026-12-05）：`--print` 預設 deny 下工具呼叫全部被拒，模型仍輸出未經工具驗證的答案；消費端無法區分「模型未呼叫工具」與「工具被拒」。
- Lead 盤點（handoff/D-012-denial-surfacing-sa.md，2026-12-05）：ommd 目前**無** CC `permission_denials` 等價物；`--output-format json` 的 result envelope（`crates/oh-my-moda-cli/src/main.rs` 之 `make_result`，約 1968 行）欄位僅 `type/subtype/is_error/duration_ms/duration_api_ms/num_turns/result/session_id/total_cost_usd/usage{…}`；`--output-format stream-json` 僅輸出 `system/init`、`assistant`（tool_use）、`user`（tool_result）事件，被拒呼叫僅以 `is_error: true` ＋人類可讀文字呈現，**無任何結構化 denial 資訊**。
- probe-b50eb0c N2（2026-12-05）：git-guard 拒絕 `git stash` 時，ommd 未逐字轉述 hook 訊息——`docs/coordination/unexecuted-cmd.log` 18:36:05／18:36:10 有 `DENY git | …` 紀錄，ommd 輸出卻僅轉述為「遭 hook 拒絕（AGENTS.md Git Worktree §7）」，**輸出未逐字含「已攔截」**。hook 本身確實執行；問題是 denial 路徑既缺乏結構化欄位、也不保留來源訊息原文，下游任何依輸出字串比對的消費端都會失敗。（本條為動機註記，不新增需求。）
- PM 裁決（backlog D-012，2026-12-05，commit 24c9fd1）：不做逐則答案標註；deny 預設行為先文件化（D-012-deny-doc，swe 另案處理）；結構化暴露屬**新功能**，由 SA 立 REQ（本文件）。

# Claude Code 行為（來源）
1. headless 文件（2026-12-05 讀取）逐字：

   > With `--output-format stream-json`, denials appear as `permission_denied` system messages, and the final result message lists them in `permission_denials`.

   【來源: https://code.claude.com/docs/en/headless（2026-12-05 讀取）】

2. Agent SDK TypeScript reference（2026-12-05 讀取）逐字（`SDKResultMessage`，success 與 error 兩個 variant 皆含）：

   > `permission_denials: SDKPermissionDenial[];`

   且：

   > ```ts
   > type SDKPermissionDenial = {
   >   tool_name: string;
   >   tool_use_id: string;
   >   tool_input: Record<string, unknown>;
   > };
   > ```

   【來源: https://code.claude.com/docs/en/typescript（2026-12-05 讀取）】

3. 同一頁之 `SDKPermissionDeniedMessage`（stream-json 的 `system` 事件，subtype `permission_denied`）逐字：

   > ```ts
   > type SDKPermissionDeniedMessage = {
   >   type: "system";
   >   subtype: "permission_denied";
   >   tool_name: string;
   >   tool_use_id: string;
   >   agent_id?: string;
   >   decision_reason_type?: string;
   >   decision_reason?: string;
   >   message: string;
   >   uuid: string;
   >   session_id: string;
   > };
   > ```

   並附註：

   > …occasionally Claude Code records a denial without emitting this event, so `permission_denials` on the result message is the authoritative record.

   【來源: https://code.claude.com/docs/en/typescript（2026-12-05 讀取）】

4. 語意重點（不改寫來源）：result 訊息的 `permission_denials` 是**權威紀錄**；`permission_denied` system 事件為 best-effort，可能缺漏，消費端不得以「未收到事件」推斷「無 denial」。

ommd 對齊目標：在不破壞既有輸出結構的前提下，補上 `permission_denials`（result）與 `permission_denied`（stream-json）兩個面向。

# 使用者故事
作為以 `--output-format json`／`stream-json` 驅動 ommd 的 wrapper／CI／下游 agent，當 ommd 在預設 deny 下拒絕工具呼叫時，我希望直接從輸出的 JSON 取得被拒呼叫的 `tool_name`／`tool_use_id`／`tool_input` 與拒絕來源，而不必用易碎的字串比對解析人類可讀文字，以便正確呈現「未經工具驗證」、觸發降級流程或產生審計紀錄。

# 功能需求 (FR)

- FR-171-01：`--output-format json` 與 `--output-format stream-json` 的最終 result 事件（`type: "result"`）**必須**包含 `permission_denials` 陣列；元素對齊 CC `SDKPermissionDenial` 並附 ommd 擴充欄位 `decision_reason_type`（見 OQ-1 裁決）：`{ "tool_name": string, "tool_use_id": string, "tool_input": object, "decision_reason_type": "permission_gate" | "user_prompt" | "hook" | "default_deny" }`。無 denial 時為空陣列 `[]`，**欄位不得省略、不得為 `null`**。
- FR-171-02：以下四類拒絕皆計入 `permission_denials`，每個被拒的工具呼叫恰一筆、依發生順序排列、不得重複或遺漏：
  1. 權限閘 deny（settings deny 規則，`loop_.rs` `permission_gate` 之 `Deny` 臂，約 686／909 行）；
  2. 互動模式權限提示中使用者選擇拒絕（`Permission denied (deny) for tool …` 路徑，約 705／930 行）；
  3. PreToolUse hook 回傳 deny（`Hook denied tool …` 路徑，約 744／973 行）；
  4. 非互動 `-p` 下的預設 deny（經 (1) 或同等路徑實現者，同適用）。
- FR-171-03：`--output-format stream-json` **必須**在每次 denial 發生時額外輸出一行 `{"type": "system", "subtype": "permission_denied", …}` 事件（**預設常開，不設關閉開關**，見 OQ-2 裁決）；必含 `tool_name`、`tool_use_id`、`message`（人類可讀摘要，逐字保留來源，見 FR-171-04）、`uuid`、`session_id`（見 OQ-7 裁決）；另含 ommd 擴充欄位 `decision_reason_type`（`permission_gate` | `user_prompt` | `hook` | `default_deny`，見 OQ-1 裁決）；可選含 `decision_reason`／`agent_id`。result 的 `permission_denials` 為權威紀錄；事件為 best-effort，**事件缺漏不得**導致 result 陣列缺漏（兩者獨立累積）。
- FR-171-04：`decision_reason`（若實作該欄位）、`message` 與 `decision_reason_type`（裁決後必含）**必須逐字保留來源訊息**（permission gate deny 訊息、hook 輸出原文，如 `已攔截：…`），不得改寫為「遭 hook 拒絕」等摘要字串；`decision_reason_type` 分類（`permission_gate` | `user_prompt` | `hook` | `default_deny`，ommd 擴充欄位，見 OQ-1 裁決）僅作分類，不得取代原文。
- FR-171-05：`is_error` 語意不變：既有 `tool_result` 仍帶 `is_error: true` 且 `content` 為人類可讀文字；stderr 之人類可讀 deny 文字保留、不得移除或弱化。`permission_denials` 與 `permission_denied` 為**純新增**，不得變更既有欄位之名稱、型別、值域或位置語意。
- FR-171-06：欄位命名對齊 CC：`permission_denials`、`tool_name`、`tool_use_id`、`tool_input`，snake_case，不得使用 ommd 自創別名（如 `denied_tools`）。`tool_input` 為該次呼叫的原始參數物件（與 tool_use block 中的 `input` 同內容）。
- FR-171-07：非互動 `-p` 預設 deny 情境下（本 REQ 的觸發主場景），至少一個被拒工具呼叫**必須**出現在 result 的 `permission_denials`（此為 D-012 問題場景的最低可測保證）。
- FR-171-08：denial 蒐集為純本地記憶體累積＋序列化，**不得**觸發任何額外模型請求、網路請求或檔案寫入。
- FR-171-09：`tool_input` 依 CC 語意原樣傳遞，不做遮蔽（CC 亦不遮蔽）；ommd 不新增額外洩漏面（不複製到新檔案、不進 log）。文件須註明 `tool_input` 可能含敏感資料（如 Bash 指令內嵌 token），消費端自負保管責任。
- FR-171-10：`permission_denials` 在 `-p`／互動／SDK 嵌入路徑一體適用於 `--output-format json|stream-json`（本 REQ 範圍限 CLI 兩種輸出格式；互動模式下的提示拒絕亦計入，規則同 FR-171-02）。
- FR-171-11：`--output-format text`（預設）輸出完全不變；不新增任何文字行、不改變退出碼。

# 非功能需求
- NFR-171-01：向後相容——純新增欄位／事件；既有消費端（含以精確比對 result JSON 的測試）僅需忽略未知鍵即可；不得更名、刪除或改型任何既有欄位。stream-json 新增事件型別為相容性新增（逐行 JSON 消費端遇未知 `type` 應忽略，文件需註明）。
- NFR-171-02：零額外模型請求、零額外網路 I/O、零額外檔案寫入（對應 FR-171-08；可由 mock transport 請求計數驗證）。
- NFR-171-03：不得新增遙測外發；`tool_input` 僅出現於既有 stdout JSON 輸出，不落新檔案、不進新 log 通道。
- NFR-171-04：序列化確定性——`permission_denials` 陣列順序＝denial 發生順序；元素不做去重、不排序；key 順序不拘，但頂層欄位名固定。
- NFR-171-05：與 Claude Code 對齊為目標（ommd parity 目標）；任何偏離 CC 語意處（如 OQ-1 的擴充欄位）須在本 REQ 或後續裁決中記錄理由，不得靜默偏離。
- NFR-171-06：效能——每筆 denial 僅一次 JSON 序列化，O(1) 附加；不得在 hot path（每次 tool dispatch）引入額外鎖競爭或分配（沿用既有 `stats` 累積模式即可）。

# 驗收條件（可測試）
- AC-171-01：`ommd -p "<會觸發 Bash 呼叫的 prompt>" --output-format json`（無任何 allow 規則，預設 deny），以 `jq` 驗證：`.permission_denials | length >= 1`；`.permission_denials[].tool_name` 至少含一筆 `Bash`（或實際被嘗試的工具名）；每元素 `.tool_use_id` 為非空字串、`.tool_input` 為 object、`.decision_reason_type` 為 `permission_gate|user_prompt|hook|default_deny` 之一；`.permission_denials` 必存在（非 null、非缺鍵）。
- AC-171-02：同場景 `--output-format stream-json`：stdout 至少一行符合 `{"type":"system","subtype":"permission_denied"`，且該行可解析、含 `tool_name`／`tool_use_id`／`message`／`uuid`／`session_id`／`decision_reason_type` 六鍵；最終 `type=="result"` 行之 `permission_denials` 結構、長度、元素順序與 AC-171-01 一致（元素同具 `decision_reason_type`）。
- AC-171-03：以測試用 PreToolUse hook（輸出固定字串如 `已攔截：test-marker-123`）觸發 deny：stream-json 之 `permission_denied` 事件的 `message`（或 `decision_reason`）**逐字含** `test-marker-123`；result 的 `permission_denials` 對應元素同樣可定位該原文（證明未被改寫摘要）。
- AC-171-04：allow 該工具後（無 denial）：result 之 `permission_denials == []`（空陣列，非缺鍵、非 null）。
- AC-171-05：`--output-format text` 輸出與未實作本 REQ 前逐位元相同（無 `permission_denials` 字樣）；stderr 仍含人類可讀 deny 文字；退出碼不變。
- AC-171-06：既有 result-envelope 相關測試（若有 golden／snapshot 或欄位集合斷言）全數通過，且行為差異僅為新增 `permission_denials` 鍵；`is_error` 語意不變（deny 不單獨導致 `is_error: true`，維持現行 error 子型別規則）。
- AC-171-07：mock transport 請求計數：實作本 REQ 前後，相同 prompt 的 API 請求數一致（零新增請求）。
- AC-171-08：互動模式下於權限提示選擇「拒絕」（或 hook deny）後結束 session：result 事件之 `permission_denials` 含該筆，且其 `tool_use_id` 與 stream-json 之 `assistant` tool_use block 的 `id` 相符。
- AC-171-09：兩個不同工具先後被拒（如先 Bash 後 Write）：`permission_denials` 依發生順序列出兩筆，`tool_name` 與各自 `tool_use_id` 正確對應。
- AC-171-10：result 之 `permission_denials` 不依賴 `permission_denied` 事件是否出現（實作不得以「事件已送出」代替填入陣列；可由單元測試直接檢查累積器，或攔截事件 sink 驗證）。
- AC-171-11：`jq -e '.permission_denials' result.json` 於 AC-171-01 場景回傳 0（鍵存在）；`jq -e 'has("permission_denials")'` 於 text 格式不適用（text 無該欄位）——兩者分別驗證，避免誤判。

# 開放問題（2026-12-05 PM 裁決，暫定工作假設；實作前可帶新證據再提裁決）
- OQ-1：`permission_denials` 元素是否加入 ommd 擴充欄位 `decision_reason_type`（`permission_gate` | `user_prompt` | `hook` | `default_deny`）？✅ **已裁決：加入**。ommd deny 來源四類、CC 僅二分；附加鍵對 CC 消費端無害；NFR-171-05 本要求偏離 CC 時記錄理由，本項即記錄。
- OQ-2：stream-json 的 `permission_denied` 事件是否提供關閉開關？✅ **已裁決：不設開關，預設常開**（與 CC 一致；避免設定面膨脹）。
- OQ-3：`tool_input` 是否遮蔽疑似機密（如 key 名匹配 `*TOKEN*|*SECRET*|*KEY*`）？✅ **已裁決：不遮蔽**，與 CC 逐字對齊；文件須註明 `tool_input` 可能含敏感資料（FR-171-09）；若未來要遮蔽另立 REQ。
- OQ-4：denial 是否持久化至 session transcript（resume 後可見）？✅ **已裁決：不持久化**；本 REQ 不含；SA-010 落地後另案評估。
- OQ-5：非 `-p` 的 SDK／嵌入式路徑是否同規則？✅ **已裁決：本 REQ 範圍限 CLI `--output-format json|stream-json`**；SDK／嵌入式路徑存在後另案，行為與本 REQ 對齊。
- OQ-6：hook 輸出超長時 `message`／`decision_reason` 是否截斷？🔶 **未裁決，移交 Lead**（PM 不越權代裁）。PM 暫定傾向：不截斷（保留原文，hook 原文屬 FR-171-04 硬性要求）；若 Lead 認為需上限，建議 64 KiB 並標註截斷。Lead 於派工工作單中明示。
- OQ-7：`permission_denied` 是否應帶 `uuid` 與 `session_id`？✅ **已裁決：帶**（ommd 已有 session_id；成本低，利於與 result 關聯，對齊 CC 型別）。

# 補充：OQ-1 擴充欄位的必填性
依 OQ-1 裁決，`decision_reason_type` 為 ommd 產出側**必填**擴充欄位，且適用**兩處**：`permission_denials` 之每個元素（FR-171-01）與 stream-json `permission_denied` 事件（FR-171-03）；CC 消費端忽略未知鍵不受影響。`decision_reason`／`agent_id` 維持選填。

# 相依
- REQ-012-non-interactive.md（`-p` 預設 deny 行為與輸出格式）
- REQ-153-permission-model.md（permission_gate 的 deny > ask > allow 語意；SA-153）
- REQ-010-session-resume.md（僅 OQ-4 涉及 session transcript；本 REQ 主體不依賴）
- D-012-deny-doc（swe 文件化 deny 預設，平行進行、不阻塞本 REQ 審核）

# 相關但不在本 REQ 範圍
- 逐則答案標註（「此答案未經工具驗證」）——PM 已否決（D-012，2026-12-05）。
- deny 預設行為本身之變更（改預設 allow、`--permission-prompt-tool` 等）——REQ-153 範疇。
- `--output-format text` 之人類輸出格式化。
- resume 後 denial 的可見性與持久化（OQ-4）。
- hook 系統本身的設計與 `allowedEnvVars` 政策（REQ-045／REQ-151 等既有 REQ）。

# 建議里程碑
**M3（PM 已於 2026-12-05 裁決：M3，不插 M2 佇列（SA-154→SA-163→SA-168）；與 SA-169／SA-170 同批候選，由 Lead 於 M3 排程；不插隊。）** 本 REQ 主體不依賴 SA-010（OQ-4 已裁決排除持久化）；REQ-153 permission_gate 已落地（SA-153），依賴滿足。可與 SA-169／SA-170 小型 parity REQ 合批派工。OQ-6 由 Lead 於派工工作單明示。未派工前不得實作。注意：本 REQ 與 D-012-deny-doc（文件化）互補不重疊；N2 之「逐字保留 hook 訊息」屬本 REQ FR-171-04 範圍，不需另開 REQ。

# 裁決紀錄
**2026-12-05 PM 裁決（handoff/SA-171-pm-ruling.md）：里程碑 M3；OQ-1～OQ-5、OQ-7 裁決如上；OQ-6 未裁決、移交 Lead（暫定傾向不截斷；若設上限建議 64 KiB 並標註）；登錄 backlog（SA-171，Source=sa，Pending，Medium，Owner=lead，2026-12-05）。紅線重申：純新增；`is_error` 語意不變；`--output-format text` 逐位元不變；FR-171-08／NFR-171-02／NFR-171-03 零新增請求／I/O／寫入／遙測；FR-171-04 逐字保留來源訊息；FR-171-07 `-p` 場景 `permission_denials` ≥ 1 筆；NFR-171-04 順序＝發生順序、不去重；NFR-171-06 O(1) 附加、不加鎖競爭。派工前置：Lead 於 M3 排程並裁決 OQ-6。登錄不構成派工。**

# 變更紀錄
- 2026-12-05：初版（SA 依 handoff/D-012-denial-surfacing-sa.md 撰寫；來源：CC headless 文件、Agent SDK TypeScript reference（2026-12-05 讀取）、probe-88f02b2 S3/N4、probe-b50eb0c N2、Lead 盤點 2026-12-05、PM 裁決 backlog D-012 commit 24c9fd1）。
- 2026-12-05：PM 裁決（handoff/SA-171-pm-ruling.md）：里程碑 M3；OQ-1（加入 decision_reason_type，必填）、OQ-2（不設開關、預設常開）、OQ-3（不遮蔽 tool_input）、OQ-4（不持久化至 session transcript）、OQ-5（範圍限 CLI 兩種 output-format）、OQ-7（permission_denied 帶 uuid＋session_id）；OQ-6 移交 Lead。OQ 區塊、FR-171-01/03/04、建議里程碑改寫為裁決結果；新增「裁決紀錄」節。
