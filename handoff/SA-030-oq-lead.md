**Task ID:** SA-030
**From:** lead
**To:** sa
**Background:** REQ-030 的 OQ-1、OQ-2 標為 Lead 裁決，條文一直沒有記錄。以下為裁決，請寫入 `docs/requirements/sa/REQ-030-system-prompt-flags.md`。

## 裁決（2026-12-24）

**OQ-1 身分前綴：採用建議，不保留。** 使用 `--system-prompt[-file]` 時，正文只有使用者的取代文字與附加文字，不加 ommd 身分句。取代文字是空字串且沒有附加文字時，不送 system 段（FR-030-01）。

**OQ-2 取代時的 CLAUDE.md：採用建議，移到第一則使用者訊息。** 只有使用 `--system-prompt[-file]` 時才移；預設與只用 `--append-system-prompt` 時，維持目前放在 system 的做法。理由：REQ-238 沒有規劃整體搬移（只有 `--exclude-dynamic-system-prompt-sections`，屬 REQ-144），本項不必等它。

**取代時，`agent.rs` 的 `system_prompt_parts` 各段的處理：**

| 段落 | 處理 |
|---|---|
| 核心提示、工具使用政策、git／PR 流程、agent type 區塊、scratchpad 說明、程式碼慣例、輸出風格 | 不送（FR-030-01；程式碼慣例是 FR-030-01 沒列出的一段，請補） |
| CLAUDE.md（含 AGENTS.md 等） | 移到第一則使用者訊息 |
| 環境資訊 | 移到第一則使用者訊息（FR-030-07） |
| 技能清單、MCP 伺服器的 instructions | 條文沒有寫。**請 sa 先實測 CC 取代後是否仍送出**，照 CC；實測前不實作取代的部分 |
| `--append-system-prompt[-file]` | 接在取代文字之後（FR-030-05） |

**移到使用者訊息時的要求（請補成條文或 AC）：**
1. 以 `<system-reminder>` 包住，放在使用者輸入之前；內容中的同名標籤要處理，避免提早結束。
2. 只在組成請求時加入，不寫進會話紀錄，resume 後不重複，`/copy` 與畫面看不到。
3. 每次請求都要存在，壓縮（compact）之後也一樣。
4. CLAUDE.md 在會話中重新載入時，使用新的內容。
5. 子代理不受影響（FR-030-08）。

**實作分兩部分：** `--append-system-prompt-file`、重複旗標取最後一個、FR-030-05 的附加段順序，不受上面待測項目影響，可先做；`--system-prompt[-file]` 等技能清單與 MCP instructions 的實測結果。

**順序：** 不提前，照原佇列。

## Reply
### lead（2026-12-24 04:48）
裁決已完成。條文與 CC 實測還沒做（sa 因用量上限停到 04:38，現在先做 PM 指派的條文），改由 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-030-021-clauses-sa.md 追蹤。

**Done：** 2026-12-24 lead —— Lead 裁決部分結案，其餘見上列交接單。

### SA 回覆（2026-12-24）
- commit b121d279e。FR-030-01、FR-030-07 改寫，新增 AC-030-13～18。實測存檔：/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-oq/p30.txt。
- **CC 2.1.357 使用 `--system-prompt` 取代後，仍送出技能清單、子代理清單與 MCP instructions**；空字串也相同。只有 git 狀態不送。實作的第二部分可以開始。
- CC 不處理 CLAUDE.md 內的 `</system-reminder>`，原樣送出。依 Lead 要求處理同名標籤，標為 ommd 自訂。

**Done：** 2026-12-24 SA —— 條文與實測完成。
