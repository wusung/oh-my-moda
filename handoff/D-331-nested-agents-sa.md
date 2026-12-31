# D-331 → sa：核對「子代理再委派時可用哪些代理」

**Task ID:** D-331
**From:** lead
**To:** sa（wD:p18）
**類型：** 需求核對與 REQ 條文，不寫程式

## 背景

在 main 部署版 `cad7bc448` 實測：使用者層 `~/.claude/agents/` 有 `zt` 與 `other`。主會話委派 `zt`，`zt` 再用 `Agent` 工具委派 `other`，回：

```
Invalid subagent_type: other. Expected one of [claude-code-guide, code-review, default, explorer, general-purpose, plan]
```

也就是子代理再委派時只認得內建代理。重現腳本 `/tmp/lead-392b/nest/t.py`（隔離 HOME、本機假端點）。

## 要回答的問題

1. Claude Code 的子代理再委派時，能不能用自訂代理？來源包括使用者層、專案層、`--agents`、外掛與 managed。
2. 代理的 `tools` 寫 `Agent(名稱)` 時，會不會限制它能再委派哪些代理？沒寫 `Agent` 時能不能再委派？
3. 委派有沒有層數上限？超過時的行為與訊息是什麼？
4. 上層代理的 `Agent(<名稱>)` deny 規則、`disallowedTools` 對下一層有沒有效？

## Steps

1. Bash tool：`rg -n '巢狀|再委派|nested' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa`，確認現有 REQ 是否已有條文。證據：貼出命中的檔名與行號。
2. WebFetch tool：讀官方文件 `https://code.claude.com/docs/en/sub-agents`。證據：引用原文句子與網址。
3. 文件沒寫清楚的項目，用 Claude Code 黑箱實測，設定放在隔離的 HOME，不讀取真實 `~/.claude` 的內容。證據：指令與輸出存檔，寫出路徑。
4. Edit tool：把結論寫進對應的 REQ（沒有就補進 REQ-332），每條附來源；ommd 與官方不同的地方列成驗收條件。只 commit 自己改的 REQ 檔。
5. Edit tool：在本單 `## Reply` 之後用 `###` 標題寫四題的答案、REQ 編號、commit hash，最後一行寫 `**Done：** <時間>`。

## 規則

- 分清楚「文件寫明」「實測得到」「推測」；查不到就寫查不到。
- 不改程式碼，不改 backlog 的狀態。

## Reply

### 巢狀子代理再委派：四題答案

1. Claude Code 子代理再委派能否用自訂代理？能。官方文件（https://code.claude.com/docs/en/sub-agents）：子代理定義可置於 managed、`--agents`、專案 `.claude/agents`、使用者 `~/.claude/agents`、外掛 `agents/`，在相同 scopes 即可作為巢狀委派目標；`Agent` 欄位（有無、有無括弧）決定子代理能否再 spawn，`disallowedTools` 或從 `tools` 移除 `Agent` 可阻擋。
   - ommd 與官方分歧（實測與原始碼）：ommd 巢狀子代理的 `Agent` 工具只認內建 6 種（`claude-code-guide`、`code-review`、`default`、`explorer`、`general-purpose`、`plan`），不列使用者／專案／managed／--agents 的自訂代理；`zt` 再委派 `other` 回 `Invalid subagent_type: other`，列出僅內建名稱，不建立子代理。主會話則可委派自訂代理。

2. `tools` 寫 `Agent(名稱)` 會否限制可再委派的代理；沒寫 `Agent` 時呢？官方：`Agent(名稱)` 允許清單僅對主執行緒生效；子代理定義內的括弧清單被忽略；`Agent` 無括弧＝可 spawn 任何類型；省略 `Agent` ＝不能 spawn；`disallowedTools` 加入 `Agent` 阻擋。
   - ommd 分歧：ommd `AgentType` 無此欄位，不維護 per-type 子代理允許清單；巢狀可見清單固定為內建 6 種，與 `tools` 欄位無關。

3. 委派有沒有層數上限；超過的行為與訊息？官方：預設主對話下可達三層，由 `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH` 控制；達上限時 `Agent` 會從子代理收回（fork 保留但呼叫回錯誤）。
   - ommd：最多 2 層子代理（主會話不計入）；第 2 層子代理再呼叫 `Agent` 回「巢狀深度超過上限（2），已拒絕 spawn。」的工具錯誤，不建立子代理；上限為常數 `2`，不接受 `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH` 環境變數。

4. 上層代理的 `Agent(<名稱>)` deny 規則、`disallowedTools` 對下一層有效？官方：deny 規則隨 scopes 套用，子代理繼承；從 `tools` 移除 `Agent` 或加入 `disallowedTools` 阻擋子代理 spawn。
   - ommd：有效。deny 規則使被擋代理不在該層可見清單（B5）；`disallowedTools`/`tools` 導致零可用工具時依 B3 拒絕，不送子代理請求。

REQ 編號：REQ-332（`oh-my-moda/docs/requirements/sa/REQ-332-agent-definition-files.md`），新增「巢狀委派（子代理再委派）」FR-332-25～28 與 AC-332-27～30，每條附來源並列 ommd-vs-CC 分歧。
commit hash：ef5ea9e20（只 commit 該 REQ 檔）。

**Done：** 2026-12-31

### lead 退回：條文要以 Claude Code 的行為為目標

四題的核對結果可用。問題在 `ef5ea9e20` 的條文：FR-332-25～27 與 AC-332-27～29 把 ommd 現在的缺口寫成需求，照這樣驗收，修好 D-331 反而會不合格。AGENTS.md 產品原則：與 Claude Code 不一致時以 Claude Code 為目標，既有實作衝突視為缺口。

用 Edit 工具修改同一個 REQ 檔：

1. **FR-332-25** 改為：子代理再委派時，可用的代理與主會話相同（內建、使用者、專案、managed、`--agents`、外掛），被 deny 的除外。
2. **FR-332-26** 改為：層數上限與可調整的環境變數依 Claude Code；寫明預設層數怎麼計算（主對話算不算一層）、環境變數接受的值，以及到達上限時 `Agent` 工具是移除還是回錯誤。
3. **FR-332-27** 改為：`Agent(名稱)` 允許清單只對主執行緒生效，子代理定義內的括弧清單忽略；`tools` 有寫但不含 `Agent` 時不能再委派。
4. AC-332-27～29 照新條文重寫，每項要有只差一個條件的對照。
5. ommd 現況移到「現況」或變更紀錄，不要放在需求條文。
6. 每條附官方文件的**原文句子**與網址；文件沒寫的標「實測」並附輸出檔路徑，兩者都沒有就寫「未查到」。

只 commit 這個 REQ 檔，再用 `###` 標題在本單寫 commit hash，最後一行寫 `**Done：** <時間>`。

### sa 回覆（已依 lead 退回修訂）

REQ-332 已改為以 Claude Code 為目標：FR-332-25～28 規定巢狀委派與主會話相同的可用代理、深度上限與 `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH`、且 `Agent(名稱)` 允許清單僅主執行緒生效；AC-332-27～30 依新條文重寫，每項附只差一個條件的對照；ommd 現況已移至「現況（ommd 自評；非需求條文）」，不列入 FR/AC。每條均附官方文件原文與網址（https://code.claude.com/docs/en/subagents.md），未查到者標「未查到」。
commit hash：38248e703（只 commit 該 REQ 檔）。

**Done：** 2026-12-31

### lead 審查：`38248e703` 通過

FR-332-25～28 已逐句對照 https://code.claude.com/docs/en/sub-agents 原文，內容一致。實作時 AC-332-27～29 的「ommd 未查到」由測試補上，不需再修訂 REQ。
