# 功能描述
`--prompt-suggestions [value]` 選項允許使用者開啟或關閉提示建議。v1 範圍（2026-12-05 PM 裁決縮小）：**flag 解析＋互動模式的靜態常見建議清單＋`false` 關閉**。

# 範圍變更聲明（2026-12-05，PM 裁決）
原 REQ 涵蓋 FR-01～FR-04。驗收（`docs/acceptance/SA-046.md`，2026-12-05）判定：
- FR-02（print/SDK 模式依上下文輸出建議）：未實作，且 print 模式輸出建議會污染 stdout → **移除**（print 路徑「不輸出」改為規格要求）。
- FR-03（依會話狀態／最近命令／代碼上下文的上下文感知建議）：**移出本 REQ**，移入新 REQ（互動輸入層）。
- FR-04（Tab 接受建議）：**移出本 REQ**，併入同一新 REQ。
- NFR-02（上下文不足時降級）：隨 FR-03 一併移出新 REQ；v1 為靜態清單，無上下文可言。

# Claude Code 行為（含來源，供上下文對照，非 v1 規格）
Claude Code 的 prompt suggestions 為上下文感知：模型每次回應後以背景請求（同一模型，重用 prompt cache）產生下一個使用者輸入建議；顯示為灰字；`Tab` 或 `→` 放入輸入框；開始輸入即關閉；plan 模式、冷 cache、用量上限附近不產生；可經 `promptSuggestionEnabled` 設定或 `CLAUDE_CODE_ENABLE_PROMPT_SUGGESTION=false` 關閉；print 模式預設不產生，`-p --output-format stream-json --verbose --prompt-suggestions` 時發出 `prompt_suggestion` 訊息。【來源: https://code.claude.com/docs/en/interactive-mode.md（Prompt suggestions 節，2026-12-05 讀取）；https://code.claude.com/docs/en/cli-reference（`--prompt-suggestions`，2026-12-05 讀取）】

**v1 與 CC 的刻意差異**：v1 為靜態清單、無上下文分析、無背景模型請求、無 Tab 接受；與 CC 同名旗標僅語義部分對齊（見開放問題）。完整對齊由新 REQ（FR-03/04 落點）承接。

# 使用者故事
作為一個想要加速輸入的開發者，我希望能開關提示建議功能，並在互動模式看到常見指令的建議清單，這樣我不必記憶所有指令。

# 功能需求 (FR)
- FR-046-01: 系統必須接受 `--prompt-suggestions <value>` 選項，`value` 為 `true|false`（預設 `true`）；非法值解析失敗（exit 2）；`--help` 列出此旗標。
- FR-046-02: 互動模式且功能開啟時，系統於每個互動提示處印出**固定（靜態、與上下文無關）的常見建議清單**（現行實作：`/help`、`/exit`、`/clear`、`/config`、`What is the status of my task?`、`Show me the recent changes`）；`--prompt-suggestions false` 時不印出。
- FR-046-03: print/SDK 模式（`-p`）**任何情況下不得輸出建議內容**（僅旗標解析生效）；建議輸出不得進入 `-p` 的 stdout。

# 非功能需求
- NFR-046-01: 建議清單為靜態，產生成本 O(1)，不得增加回應時間、不得發起額外模型請求。
- NFR-046-03: 建議內容不得包含敏感資訊（現行靜態清單為公開指令，天然符合）。

# 非目標（本 REQ 不做）
- 上下文感知建議、Tab 接受、背景模型請求、`prompt_suggestion` stream-json 訊息（移交互動輸入層 REQ）。
- CC 的開關體系（`promptSuggestionEnabled`、`CLAUDE_CODE_ENABLE_PROMPT_SUGGESTION`）（移交互動輸入層 REQ）。

# 驗收條件（可測試）
- AC-046-01: `ommd --help` 列出 `--prompt-suggestions <VALUE>`（possible values: true, false，default: true）；`ommd --prompt-suggestions`（缺值）→ 解析錯誤，exit 2。
- AC-046-02: 互動模式（PTY、stdin EOF）`--prompt-suggestions true` → 輸出 `Suggestions:` 區塊與靜態清單；`--prompt-suggestions false` → 無 `Suggestions:` 區塊，直接進入提示並正常結束。
- AC-046-03: `-p "test" --prompt-suggestions true`（含 `--output-format stream-json`）→ stdout 無任何建議輸出（無 `Suggestions:`、無 `prompt_suggestion` 訊息）。
- AC-046-04: `--prompt-suggestions maybe` → 解析錯誤，exit 2（possible values 校驗）。

# 相依
- 無外部相依；實作已存在（`crates/oh-my-moda-agent/src/agent.rs` 靜態清單；旗標於 CLI 解析層）。

# 建議里程碑
M2（已交付、部署中；本次為範圍修訂，不新增實作）。

# 開放問題
- 無（原開放問題隨 FR-03/04 移入新 REQ）。

# 變更紀錄
- 2026-12-05：初版。
- 2026-12-05：依 PM 裁決（commit 8920aa3）縮小範圍：移除 FR-02（print/SDK 上下文建議）；FR-03（上下文感知）、FR-04（Tab 接受）、原 NFR-02 移入新 REQ（互動輸入層 prompt suggestions）；AC 重寫為 v1 可測試條目；v1 與 CC 行為差異明列於上。驗收仍以 `docs/acceptance/SA-046.md` 判定；本修訂使 AC-01（print 不輸出之規格化）、AC-02、靜態清單三項成為可通過項。

# 2026-12-31 D-356 處置：實作 CC 的 `-p` 語意（取代 FR-046-01～03、AC-046-01～04）

- CC：`--prompt-suggestions [value]`，值為 true/false/1/0/yes/no/on/off；print 模式在每回合後送 `prompt_suggestion` 訊息，需要 `--print`、`--output-format stream-json`、`--verbose`（https://code.claude.com/docs/en/cli-reference ）。訊息欄位 `type`、`suggestion`、`uuid`、`session_id`（https://code.claude.com/docs/en/agent-sdk/typescript ）。（CC 2.1.358 實測：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/d-356/out/suggest_text.txt`、`suggest_bad.txt`）。
- ommd 現況（讀碼）：旗標只設定欄位，沒有任何輸出端；`true`／`false` 無差異，FR-046-02 的靜態清單不存在。
- FR-046-04：可省略值（省略＝true）；接受上列八個值，其他值解析失敗。
- FR-046-05：值為真且不是 `-p` 搭配 stream-json → stderr `Error: --prompt-suggestions requires --print and --output-format=stream-json ...`、非 0、不發請求。
- FR-046-06：值為真且條件齊備時，回合結束後以同一模型另發一次請求產生建議，送出一行 `prompt_suggestion`；沒有建議可給時不送，產生失敗不影響結束碼。
- FR-046-07：不帶旗標時不發額外請求、不輸出。互動模式的灰字建議屬 REQ-198，不在此。
- AC-046-05：`-p x --output-format stream-json --verbose --prompt-suggestions`，stub 回傳建議 `MARK-S` → 輸出含一行 `type:"prompt_suggestion"`、`suggestion` 含 `MARK-S`。對照：拿掉旗標 → 沒有該行，模型請求少 1 次。
- AC-046-06：`-p x --prompt-suggestions true`（text 格式）→ 非 0、stderr 含 `requires`、模型請求 0 次。對照：值改 `false` → 正常回覆。
