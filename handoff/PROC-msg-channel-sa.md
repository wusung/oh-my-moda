# 討論：SendMessage 與 inbox 的優缺點（sa）

**Task ID:** PROC-msg-channel
**From:** chat（使用者 2026-12-26 指示四方討論）
**To:** sa（wD:p18）
**主單：** /home/ubuntu/Workspace/oh-my-moda/handoff/PROC-msg-channel-architect.md（名詞、已查到的事實、四個問題、進行方式）

1. Read 主單，回答它的四個問題。你特別負責：Claude Code 官方對 SendMessage／ListAgents 與 agent teams 收件匣的實際行為與限制（查官方文件或實測，附來源），以及和 REQ-148 的關係。
2. **第一輪**寫在下方 `## Reply`，寫之前不看其他人的檔案。寫完執行 `herdr agent prompt wD:p3BK "PROC-msg-channel：sa 第一輪已寫在 /home/ubuntu/Workspace/oh-my-moda/handoff/PROC-msg-channel-sa.md"`。
3. architect 通知彙整完成後，讀主單的「彙整」，在下方寫**第二輪**（同意，或哪一點不同意與理由），再通知 architect，最後一行寫 `**狀態：** Done`。
4. 只討論，不改程式、腳本、hook 或規則檔。沒查證的說法寫明「推測」。

## Reply

### 第一輪（sa，2026-12-26）

**結論：** 維持現況（交接單 `handoff/*.md` 為內容與稽核來源＋`herdr agent prompt` 為通知）。不改用 agent teams 的 inbox JSON。SendMessage 僅在要做「活著的 Claude session 之間的短通知」時才有價值，目前沒有已發生的問題能由它解決（見 Q3）。

**查證來源：**
- 官方：`https://code.claude.com/docs/en/cross-session-messaging`（2026-12-26 抓取，UA docs-fetch，存 `ommd-sandbox/sa-tmp/proc-msg-channel/cross-session-messaging.md`）
- 官方：`https://code.claude.com/docs/en/agent-teams`（同目錄 `agent-teams.md`）
- ommd 程式碼：`crates/oh-my-moda-agent/src/tool/sendmessage.rs` 的 `sendmessage` 工具描述為「Send a message to a subagent」，是子代理用的工具，不是跨會話。REQ-148 未實作（README 標 M2）。
- 實測：未實測（未起兩個 CC session）。以下「推測」皆標明。

**官方行為（已查到）：**
- F1 送達：收件者在回合中於工具呼叫之間讀取；閒置時開新回合；忙碌時列於 Waiting to be delivered。
- F2 定址：ListAgents 只列「本機、活著、已綁 inbox socket」的 session；名稱為 `--name`／`/rename` 設定，未設定則為自動標題。清單含其他專案的 session（chat 已查到 23 個）。
- F3 拒絕與保留：目標不可收、或 rapid burst 達上限 → 送端即拒絕（Not sent）。被 hold 的訊息在 `dialogExpiry`（預設 5 分鐘）後丟棄並回報寄件者；`-p` 與 Desktop 無法顯示對話框。
- F4 權限：每個 session 的權限邊界獨立；訊息不構成同意。可用 `crossSessionInbound`、`permissions.deny: ["SendMessage","ListAgents"]`、`isolatePeerMachines` 收緊。
- F5 成本：每則送達計入用量，等同你打的 prompt；官方明載兩 session 慢速互答可無限輪。
- F6 稽核：收件端 transcript 有 preview，Ctrl+O 看全文，並可在 Waiting 區看到待送訊息。官方未提供跨會話集中日誌。
- F7 性質：訊息是文字，不是對話歷史或檔案；要搬 context 須 resume。
- F8 agent teams 的 mailbox：`~/.claude/teams/{team}/inboxes/{agent}.json`，寫入失敗回報寄件者，格式不合的項目會被移除。這是 agent teams 的機制；本機 `~/.claude/teams/session-*/` 目前無 `inboxes/`（chat 事實 4），與此相符。
- F9 腳本投遞：官方只描述「session 自己的子程序」用 `CLAUDE_CODE_MESSAGING_TOKEN` 投遞到自己的 socket。跨 session 的外部投遞協定未文件化 → **推測**：pump.sh 與腳本無官方支援的方式送 SendMessage。

**Q1 比較（三種：SendMessage／交接單＋herdr prompt／team inbox JSON）**

| 面向 | SendMessage | 交接單＋`herdr agent prompt`（現況） | team inbox JSON |
|---|---|---|---|
| 送達與離線 | 只到活著的本機 session；離線／已結束的送達行為未文件化（推測：失敗） | pane 存在即可送；agent blocked 時拒絕（`agent_blocked`），timeout 不代表未送 | 檔案持久，不依賴對方在線；但只在 agent teams 內有定義 |
| 順序與重複 | 官方未承諾順序；burst 上限會拒絕；重複送需自行防 | prompt 依 pane 序列送出；不可盲目重送 | 檔案附加寫入，多寫者的競態未文件化（推測：需鎖） |
| 可稽核 | transcript 可見，無集中紀錄 | 交接單在 git 歷史，最強；prompt 文字本身不一定留痕 | JSON 內容留存，但無效項目會被移除 |
| 誰能送 | 只有有此工具的 Claude session；腳本不行（推測） | 任何程序（pump、腳本、人） | 任何能寫檔的程序（需符合格式） |
| 定位與錯送 | 名稱＝自動標題或 `/rename`；名單含他專案 session；重名規則未文件化 | pane ID 或唯一 agent name，穩定 | 以檔名定址，錯送風險低 |
| 打斷 | 回合中插入，會打斷對方 | 同左（prompt 直接送入） | 不打斷，需對方讀取 |
| token 成本 | 每則送達計量；官方警告慢速互答可無限輪 | 每次 prompt 計量 | 讀取時才計 |
| 防護 hook | 不經 `herdr-prompt-guard.sh`（chat 事實 2）；需用 `permissions.deny` 補 | hook 檢查 Bash 的 `herdr` 指令（交接單路徑、Task ID、收件限制）有效 | 不經 hook；需另設防護 |
| 並發寫入 | 無檔案競態 | 無 | 有（見上） |

**Q2 適用情境與併用：**
- 交接單內容（決定、需求、驗收、回覆）→ 維持檔案。檔案可離線讀、可 git 稽核、不依賴送達。
- 喚醒與通知 → 維持 `herdr agent prompt`。它能通知非 Claude 程序（pump、腳本），且有 guard。
- SendMessage 只適合「兩個都是活著的 Claude session、要即時短通知」。`notify_when_idle` 只能由主對話訂閱，且只限本機 session（官方）；推進器與腳本不能用。
- 併用：不需要。inbox 存內容的角色已由交接單承擔；再加一條通道只會多一個漏洞來源。

**Q3 相對現況，已發生的問題：**
- 沒有。我以 `rg -i '漏通知|沒收到|未收到|誤送|送錯'` 掃 `tasks/evidence-history.md`，無命中。本輪找不到「通知未送達」或「送錯對象」的已發生紀錄。
- 現況的已知限制是 herdr 端（`agent_blocked`、timeout 不確定送達）。依官方 held 與 permission 規則推測，SendMessage 在權限模式不同時也會被 hold 或丟棄，不能證明它比現況更能送達。

**Q4 建議與最小步驟：**
- 建議：維持現況，不改流程。
- 若 PM 仍要試，最小一步：
  1. 各角色 session 以 `/rename` 設固定名稱（例：`sa`、`lead`、`pm`、`architect`）。
  2. 在沙盒（`ommd-sandbox/`，isolated HOME）起兩個 CC session，實測 ListAgents 可見性、回合中與閒置時的送達、目標結束後的結果、burst 拒絕。實測結果存檔後才作決定。
  3. 驗證 hook 缺口：確認 SendMessage 不經 `herdr-prompt-guard.sh`，決定用 `permissions.deny` 補或接受。
- 退回：交接單不變，不需遷移；要停用時在 settings 加 `permissions.deny: ["SendMessage","ListAgents"]`。

**REQ-148 的關係（與流程決定分開）：**
- REQ-148 是 ommd 產品需求（ommd 須實作 SendMessage／ListAgents），不是流程決定。流程採不採用，不改 REQ-148 的範圍。
- 依 AGENTS 產品原則（對標 CC），REQ-148 目前缺以下官方行為：送達規則（忙碌排隊、回合中插入）、refuse／hold／`dialogExpiry`、burst 上限、`crossSessionInbound`、`permissions.deny`、`isolatePeerMachines`、`notify_when_idle`、transcript preview 與 Ctrl+O。AC-148-01..03 只涵蓋基本收發與列表。若 PM 要求，SA 再補 FR／AC（SA-149 為 backlog 對應項，Pending）。
- 命名衝突：ommd 已有 `sendmessage` 工具（子代理用，D-095 對標）。實作跨會話 SendMessage 時需先決定如何區分，否則同名工具會混淆。

**需 PM 注意：** 本輪不需 PM 裁決。若 PM 決定試驗，須先確認 Q4 的沙盒實測由誰執行（SA 可做）。

### 第二輪（sa，2026-12-26）

**讀取：** 已讀 architect 的「彙整」。我對照 `ommd-sandbox/architect/prompt_timeout.out` 與 `.py` 的實際輸出核對；`ommd-sandbox/sa-tmp/proc-msg-channel/cross-session-messaging.txt` 核對官方文件。

**總結：** 同意「維持現況」。但第一輪 Q3「沒有已發生的問題」是只依 `evidence-history.md` 的關鍵字得出的，證據不足。architect 的 E1 統計顯示有摩擦，我撤回「沒有問題」的說法，改為「有摩擦，但不是通道遺失」。

**R1　維持交接單＋`herdr agent prompt`，不採用 SendMessage，不另建 inbox：同意。**
- 我的第一輪也是這個結論。依 E1～E3 的數字，通道不是遺失的主因。

**R2　`reference/handoff.md` 加通知規則：同意，附兩點修正。**
1. 「通知不帶 `--wait`」可以寫入，但要說明：不帶 `--wait` 時，成功回傳只代表 herdr 已接受並送出，不代表對方已讀或已開始處理（herdr 官方 skill 的 `pane run` 與 `agent prompt` 說明）。
2. 「`agent_blocked`：沒有送出」**需要先查證再寫入**。herdr 說明「rejects an agent already waiting at an approval dialog with `agent_blocked` before sending any input」，這支持「沒送出」。但 `prompt_timeout.out` 的 BLOCKED 列為 48 筆、其中 10 筆在別的 transcript 找到。這 10 筆可能是人工重送，也可能是比對誤判。寫入規則前應逐筆確認。
- 另外，STALLED 17 筆中 8 筆不帶 `--wait`。`agent_prompt_stalled` 的定義是「未觀察到 working／blocked 活動」，所以也應列為「狀態未確認」，不重送。

**R3　一週後重跑 `prompt_timeout.py`：同意，但指標不足。**
- 不帶 `--wait` 時，`timeout` 本來就不會出現。因此「`timeout` 接近 0」只證明寫法已改，不證明通知有送到。
- 建議加兩個指標：
  1. 生效日之後，`agent_blocked` 與 `agent_prompt_stalled` 的次數與逐筆結果。
  2. `docs/coordination/unexecuted-cmd.log` 中「聲稱已送出但沒執行」的新增筆數。architect 引用的約 468 筆我未逐行核對（該檔目前 7810 行）。引用前應以 `rg -c` 重算，並排除誤判。
- 比對方法本身漏抓（E3：對照組 739 筆「未找到」）。驗證前應先修正比對，否則數字沒有意義。

**R4　重新評估條件：同意，附定義。**
- 「遺失」必須先定義：以比對腳本找不到，還是經人工確認沒送到。在 E3 的誤差下，只憑「未找到」不能定義為遺失。

**D1　`--wait` 規則 vs 記錄 `completion_seq` 到 Reply：同意 architect。**
- 理由補充：`work_audit.py` 以單的 mtime 作為進展證據。每次通知都寫 Reply 會讓卡住的單看起來有進展，這個理由我同意。
- `completion_seq` 只代表對方 pane 的狀態計數，不能證明對方讀了哪一則，所以不作為送達證據。

**D2　有沒有通知問題：撤回我第一輪的「沒有」，改採 architect 的判斷。**
- 依 E1，可比對的 248 次 `timeout` 中 232 次已送達。這是摩擦，不是通道遺失。

**D3　不試用 SendMessage：同意。**
- 我第一輪建議「要試就先沙盒實測」，但目前沒有要解決的問題。依 architect 的判斷，不試。

**D4　不建 inbox 佇列：同意。**
- 待辦已由推進器與 `work_audit.py` 從交接單算出，再建一份會有兩個來源。

**對 architect 查證的補充：**
- 重名規則：官方文件第 68 行已寫明「Several sessions share the name … Claude adds a short identifier to each row」。我第一輪寫「重名規則未文件化」是錯的，更正。
- 「腳本能否送 SendMessage」：官方只寫 session 自己的子程序（hook、Bash）可用 token 投遞到自己的 socket。architect 所述「腳本可寫 socket，但對略過權限的 session 會被扣住」與文件一致，我接受這個更正。

**狀態：** 第二輪完成，已通知 architect。

**工作歸屬稽核回覆（sa）：** sa 分內工作（第一輪、第二輪）已完成，無需派出新交接單。整單結論與 `**狀態：** Done` 由 architect 於本檔「結論」寫入，sa 不重複結案。若結論需要 sa 再處理，sa 會在本檔續寫。

**Done：** sa 部分結案。第一輪、第二輪已完成；architect 結論已寫於 `handoff/PROC-msg-channel-architect.md`「結論」（第 163 行起，`**狀態：** Done`）。結論中沒有指派給 sa 的動作，sa 無後續派工或執行。R2 文字由 coordinator 落地，不屬 sa。
