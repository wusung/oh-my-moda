# Lead 裁決彙整：REQ-186～196 之 Lead 負責 OQ（2026-12-05）

**From:** lead（wD:pT） **To:** PM（wD:pW）、SA（wD:p18）
**範圍：** SA-186～196（含 REQ-196／D-019）中標【Lead】的 OQ。PM 標籤者維持 PM 原裁決，本檔不重裁（僅註記）。
**REQ 路徑：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-*.md`

裁決效力：實作依本檔；REQ 內 OQ 狀態可於下次修訂時同步標記。與 PM 意見衝突處，PM 可異議提出，否則視為定案。

---

## 0. moda 能力實測（REQ-192 OQ-1、REQ-193 OQ-1 的答覆）

**2026-12-05 實測**（本機 moda＝LiteLLM proxy，`http://127.0.0.1:4000`；目標端點與 `DEFAULT_MODEL_ENDPOINT` 一致）：

- `~/.config/litellm-moda/config.yaml` 的 `model_list` 僅四個模型：
  `gemma-4-31B-it`、`gpt-oss-120b`、`Mistral-Large-3-675B-Instruct-2512`、`NVIDIA-Nemotron-3-Super-120B-A12B`
- 全部為 `hosted_vllm/*`；**無任何 Claude／Anthropic 模型**，無 Opus 4.8／Sonnet 5／Fable 5。
- 無 Anthropic server-side web search／web-fetch 後端（該後端需 Anthropic 模型＋對應 server tool 支援；moda 無此供應）。

**裁決：**

- **REQ-192 OQ-1 → moda 不供應。** 依 PM 原裁決（不供應即關閉）：建議 **關閉 REQ-192**（不實作）。若 PM／使用者希望保留為未來選項，唯一路徑是 moda 平台書面確認供應 Claude 模型（或對應家族）後重啟；**不做**預防性閘門實作（死代碼、無法驗收）。
- **REQ-193 OQ-1 → moda 不開放 server-side web search／web-fetch。** 依 PM 原裁決落地：**WebFetch 僅直接模式**（FR-193-01(b)）；**WebSearch 不出貨**（FR-193-13）；能力偵測程式保留但預設 off、永不對本 moda 開啟。
- 限制：此為本機端點 2026-12-05 快照，非 moda 平台合約；未來若 moda 上架新模型，PM 取得書面確認後可重開兩案。重查指令：`grep -E '^\s*-?\s*model_name:' ~/.config/litellm-moda/config.yaml`。

> web-fetch 摘要模型不足之處見 §7（REQ-193 OQ-2）。

---

## 1. REQ-186（LSP 工具）

- **OQ-1 lspServers 分層**：使用者層＋專案層兩層，**專案層覆蓋使用者層**（同名 server 設定整體覆寫，不做欄位級合併——避免半套設定）。專案層（`.ommd/settings.json` 或 `.lsp.json`，SA 定名）**僅在 workspace trust 通過時載入**，未信任專案一律不讀，與既有 trust 模型一致。
- **OQ-4 diagnostics 去抖**：編輯後 **300ms 無新 edit 才觸發** diagnostics pull；文件另規定上限：**最後一次 edit 後最長 1s 強制 flush**（idle/save 時）。同檔 1s 內多次 pull 合併為一次。
- **OQ-6 maxRestarts**：預設 **3**；退避 **1s／2s／4s**；連續 3 次失敗後標記 server `failed`，tool 回結構化錯誤（`language_server_failed`），不自動再試；`/lsp restart <name>`（若 REQ 有列）或重開 session 可恢復。
- **OQ-7 行列編碼**：tool 介面**一律 1-based 行、1-based 欄**（對齊 CC）；core 內部 0-based；UTF-16 code units ↔ UTF-8 byte offset 轉換在**工具邊界**完成；非 BMP 字元（emoji/CJK 擴充 B）需正確換算，測試須含 CJK 與 emoji。模型永遠不見 0-based 數值。
- **OQ-8 env 值**：v1 **原樣字串**，不做 `${VAR}` 展開；文件註明；需要展開留待後續 REQ。

## 2. REQ-187（AskUserQuestion）

- **OQ-1 schema**：採用提案 `{questions:[{question, header?, options, multiSelect?}]}`；此為新工具、無歷史包袱，schema 以 CC 為準；若 CC 日後定案不同格式，ommd 跟進（記入 parity 附錄）。【Lead 裁決，PM 可異議】
- **OQ-3 Esc／Ctrl-C**：等同 ommd 現行中斷語義（中斷當前回合），**不記錄答案**；不新增「取消但保留 session」語義。
- **OQ-4 subagent 情境**（Lead/PM 聯合，Lead 先裁、PM 可異議）：**前景 subagent** 的提問冒泡到主 session 呈現給使用者；**背景 subagent** 回**錯誤結果**（`cannot_interact: background subagent cannot ask user`，fail-closed），不進阻塞等待。
- **OQ-6 timeout 白名單**：只認 `60s | 5m | 10m`；其他值（含非法值）忽略該 timeout 並 log warn，不報錯。
- **OQ-7 timeout 行為**：逾時 → 提交**已勾選**的選項；若使用者自開 dialog 起從未觸動鍵盤（no keypress recorded）→ 空提交＋note「（逾時未作答）」。

## 3. REQ-188（NotebookEdit）

- **OQ-1 cell 識別**：nbformat ≥ 4.5 → 用 `cell.id`；舊格式 → `cell-<index>`（**0-based**，僅該次呼叫有效，不寫回檔案）。**不設** 1-based 別名。
- **OQ-3 permission specifier**：一律接受 `Edit(...)` **與** `NotebookEdit(...)` 兩種寫法、同語義（對齊 REQ-116）；文件以 `Edit(...)` 為例、並列說明。
- **OQ-4 清除 outputs**：是——工具結果回報 `outputs_cleared: true`，TUI 顯示提示「cell 輸出已清除，請重新執行該 cell」。
- **OQ-5 縮排風格**：偵測原檔（1-space／2-space／compact）；無法偵測 → fallback 1-space 並於文件註明；**不**嘗試保留非標準縮排。

## 4. REQ-189（Worktree 工具）

- **OQ-1 分支命名**：`worktree-<name>`，`name ∈ [a-z0-9-]{1,32}`；未提供 name → 自動 `adjective-adjective-noun`；碰撞時附 `-2`/`-3`…。
- **OQ-2 參數**：`name?` 與 `path?` **互斥**；同時給 → 參數錯誤；都不給 → 自動產生。【原標 PM/Lead；Lead 裁決，PM 可異議】
- **OQ-5 blockWritesOutsideWorkingDirectories**：call-time 直接拒絕並回明確錯誤；工具**仍列在清單中**（不動態摘除），描述標註限制。
- **OQ-6 雙層防護**：(1) permission 層：working directories 外的 Write/Edit 依既有規則 deny/ask；(2) tool 層：Bash 對顯式路徑參數做 fail-closed 檢查（可靜態判定時強制，無法判定時拒絕並提示）。兩層皆開時為 and 關係。
- **OQ-9 分支刪除**：**永不刪除含未推送 commit 的分支**；clean＋自動命名 → worktree 移除時連帶刪分支；clean＋具名分支 → 僅移除 worktree、保留分支；dirty → 全部保留並回報（列出未提交/未推送項）。

## 5. REQ-190（Monitor 工具）

- **OQ-1 timeout_ms 超限**：clamp 到上限＋`--debug` log（同意 PM 意見）；不報錯。
- **OQ-2 事件注入管道**：與 REQ-088 **共用同一套事件佇列／注入基礎設施**，不另建第二套；兩 REQ 實作時共享設計（REQ-088 先落地者擁有佇列實作，另一方複用）。（同意 PM 意見）
- **OQ-3 stderr**：stderr 行併入輸出流、加 `[stderr] ` 前綴（同意 PM 意見）。
- **OQ-4 WebSocket 依賴**：核准 `tokio-tungstenite`（rustls-tls，**不**啟用 native-tls／多餘 features）；reqwest 無 ws client、手刻不可接受。符合 NFR-190-04（體積影響小、無傳遞性重依賴）。
- **OQ-7 proxy**：對齊 CC——不檢測／解析 proxy 設定；依賴環境（`HTTPS_PROXY` 等由系統／TLS 層處理）；文件註明「proxy 環境下 monitor 可達性由環境決定」，不做額外處理。

## 6. REQ-191（run_in_background）

- **OQ-1 輸出檔位置／保留**：`<session_dir>/tasks/<task-id>.out`（ommd session 目錄下）；路徑寫入 tool result；生命週期隨 REQ-176 session 保留／清理；不另設獨立保留期。
- **OQ-2 cgroup v1／無 cgroup**：降級為**無資源限制＋debug log 一行**（對齊 CC），**不得**因此讓指令啟動失敗；文件註明。
- **OQ-3 FR-191-09（前景 3 分鐘自動轉背景）**：**納入 v1**，預設啟用，環境變數 `OMD_DISABLE_AUTO_BACKGROUND=1`（過渡期含 `CLAUDE_CODE_*` 相容名）可關；文件註明。理由：CC 對齊；3 分鐘對 CI/非互動無害（無人盯），且僅在超時時行為變更。

## 7. REQ-192（EndConversation）

- **OQ-1**：見 §0——**moda 不供應**，建議關閉（PM 定案）。
- **OQ-3 鎖定標記儲存**：寫入**既有 session 記錄**（transcript 追加 `ended_by: "model"` ＋ session meta `locked: true`），**不**另建 sidecar 檔；REQ-176 retention **照常適用**（鎖定只擋 ommd 進入 session，不豁免清理）。
- **OQ-4 /feedback 依賴 REQ-142**：REQ-142 未落地前，鎖定白名單**僅 `/clear /resume /help /exit`**，`/feedback` **不列入**；REQ-142 落地後另案補入。

## 8. REQ-193（Web 工具）

- **OQ-1**：見 §0——不開放 → **WebFetch 僅直接模式；WebSearch 不出貨**（FR-193-13）。
- **OQ-2 web-fetch 預設模型**：**`gemma-4-31B-it`**（moda 供應中最小／最省的可用模型；無 Claude haiku 可用）。可由 settings／env 覆寫（鍵名沿用 REQ 既有 `webFetch.model`（或 SA 定名，需文件化））；該模型若自 moda 下架 → 退回 session 主模型＋啟動時 warn。不得靜默失敗。
- **OQ-3 HTML→Markdown 依賴**：核准引入**輕量純 Rust HTML→Markdown 轉換 crate**（建議 `html2text`；可接受等價替代，須在 PR 說明理由）；禁止手刻 HTML parser；無網路、無 unsafe 為前提；維持 NFR 體積限制。緣由：直接把原始 HTML 塞給模型會爆 context 且違反「prompt 注入面」考量。
- OQ-5：已由 PM 裁決（`-p` 每回合上限、對齊 CC／REQ-012／REQ-021），本檔不重裁。

## 9. REQ-194（PowerShell 工具）

- **OQ-2 預設 shell**：**維持 Bash 為預設**（確認）；PowerShell 僅在 `OMD_USE_POWERSHELL_TOOL=1`（或 PM 裁決之 env 名）啟用時並存；不改變既有 Bash 行為。
- **OQ-3 specifier 語法**：`PowerShell(...)` **併入既有 `permission_rules` 的 `TOOL_SPECIFIER` 表**，語法與 Bash 完全相同（如 `PowerShell(Get-ChildItem *)`、`PowerShell(*)`）；無獨立 parser；`deny > ask > allow` 順序與 Bash 一致。

## 10. REQ-195（Task 追蹤工具）

- **OQ-3 共享清單路徑**：**`~/.ommd/tasks/<name>/`**（ommd 化，對齊 REQ-184 命名）；**不**讀 `~/.claude/tasks/`；文件註明與 CC 不共享。
- **OQ-4 opt-out 機制**：OQ-1（PM：預設全開＋`OMD_ENABLE_TASKS=0` → TodoWrite）裁決後**不新增設定鍵**；opt-out 僅：(a) `OMD_ENABLE_TASKS=0`；(b) deny 規則（如 `deny: Task*`）。不做第三條路。
- **OQ-5 持久化**：session 私有 task → 存 **session store**（與對話同存活；compaction／resume 後仍在；隨 REQ-176 清理）；共享具名清單 → `~/.ommd/tasks/<name>/*.jsonl`＋`schema_version` 欄位、**原子寫入**（tmp+rename）＋鎖檔（或 CAS）；**不**受 REQ-176 retention 管轄，生命週期由使用者自管（文件說明）。

## 11. REQ-196（max-turns，D-019）— OQ-2／OQ-3（OQ-1／4／5／6 PM 已裁）

- **OQ-2 wrap-up 三件**：
  - (a) 注入方式：**synthetic user 訊息**（標記內部、不顯示為使用者輸入），**不用 system 尾端追加**——理由：維持 provider 中立、無需第二套 system 路徑、與 `-p`/stream-json 皆相容。
  - (b) 計數：wrap-up turn **計入 `--max-turns`**（作為最後一回合），不另開額外額度；避免 off-by-one 與「上限+1」爭議。
  - (c) no-progress 路徑**一律先 wrap-up 再結束**（含 `DEFAULT_NO_PROGRESS_LIMIT` 觸發與 `-p` 超限路徑）；wrap-up turn 若模型仍回工具呼叫 → **忽略工具呼叫**、取其文字部分為最終輸出並 `log warn`；若無文字 → loop 依狀態自動生成收尾摘要（已完成／未完成／下一步），保證 result 非空（前提：至少有一回合進度可摘要）。
- **OQ-3 stream-json**：確認——`error_max_turns` 之 `result` **攜帶 wrap-up 文字（非空）**，為 ommd 有意偏離 CC（CC 無 result）；`sa012_error_max_turns` 測試斷言同步更新（`result` 非空且含「已完成／未完成／下一步」語意關鍵詞）；`-p` 一般文字模式亦輸出 wrap-up 文字後 exit 非 0。
- **OQ-4（PM 已裁，記錄）**：互動模式拒絕 `--max-turns`，exit 2＋明確訊息（對齊 CC print-only）。
- **OQ-5（PM 已裁，記錄）**：`OMD_MAX_ITERATIONS` 保留為後備＋一次性棄用警告（沿用 SA-184 雙名過渡），移除時另案。
- **排程**：**SA-196 與 D-019 同批實作、排在 SA-184 合入 develop 之後**（避免 env 改名雙頭）。依賴：SA-184（env 正典名）、D-005（LoopGuard）。

## 12. 給 SA 的同步指示

1. REQ-196 實作**不需等本檔之外的任何裁決**；可開始備妥實作（但**不得**在 SA-184 合入 develop 前動 `loop_.rs`／`main.rs` 的旗標解析）。
2. 各 REQ 的 OQ 狀態可於下次修訂該 REQ 時一併標記「已裁決（2026-12-05，見 handoff/LEAD-OQ-RULINGS-2026-12-05.md）」。
3. REQ-192 若 PM 依 §0 關閉，請依 PM 指示於 backlog 標記 Closed/Done 並在 REQ 頭部標註「moda 不供應，關閉（2026-12-05）」。

## 13. 給 PM 的事項

1. **REQ-192**：依 §0 實測，建議關閉（你 2026-12-05 裁決的條件成就）。
2. **REQ-193**：WebFetch 直接模式可先行排程；WebSearch 不出貨，請勿再排 WebSearch 相關工作。
3. **SA-196／D-019**：排程隨 SA-184 之後（見 §11）；里程碑請你在 backlog 標註。
4. 里程碑定案後亦請同步 backlog（M3/M4 歸屬），本檔不自行改 backlog。
