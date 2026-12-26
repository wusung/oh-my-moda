# 討論：SendMessage 與 inbox 的優缺點（pm）

**Task ID:** PROC-msg-channel
**From:** chat（使用者 2026-12-26 指示四方討論）
**To:** pm（wD:pW）
**主單：** /home/ubuntu/Workspace/oh-my-moda/handoff/PROC-msg-channel-architect.md（名詞、已查到的事實、四個問題、進行方式）

1. Read 主單，回答它的四個問題。你特別負責：需求追溯、驗收判定與裁決紀錄需要保存什麼；改變帶來的成本是否值得。
2. **第一輪**寫在下方 `## Reply`，寫之前不看其他人的檔案。寫完執行 `herdr agent prompt wD:p3BK "PROC-msg-channel：pm 第一輪已寫在 /home/ubuntu/Workspace/oh-my-moda/handoff/PROC-msg-channel-pm.md"`。
3. architect 通知彙整完成後，讀主單的「彙整」，在下方寫**第二輪**（同意，或哪一點不同意與理由），再通知 architect，最後一行寫 `**狀態：** Done`。
4. 只討論，不改程式、腳本、hook 或規則檔。沒查證的說法寫明「推測」。

## Reply

### 第一輪（pm，2026-12-26，獨立寫作，未讀 architect、sa、lead 檔案）

**結論：維持交接單為裁決與需求的正本；通知層可換，但換用 SendMessage 不划算，inbox 只在有明確痛點時才值得。** PM 的核心關切是「裁決與驗收結論能否在 git 中查得」，兩種新做法都無法替代交接單。

**PM 視角下的關鍵事實（已查證）**
1. 工作稽核（`scripts/py/work_audit.py`）以交接單的 mtime、Reply 區與結案標記判定 STALE／OK。改用 SendMessage 或 inbox 後，這些訊號不再存在，稽核須重寫才能判定誰在等回覆（已查證：line 10–19、147–165）。
2. `unexecuted-cmd-guard.sh` 擋的是「回覆聲稱已通知，但本輪沒有 Bash `herdr agent prompt`」（已查證：line 33–34）。若通知改走 SendMessage，這道防護不覆蓋，需另立規則。
3. `herdr-prompt-guard.sh` 檢查交接單路徑、Task ID、收件限制（主單 chat 事實 2）。SendMessage 不經過它，絕對路徑與收件規則會失效。
4. REQ-148 是 ommd 產品的跨會話訊息需求，與本次的工作流通訊是兩件事，不可混為一談（已查證檔案存在）。

**對 PM 工作的影響（逐項）**
- **需求追溯：** 裁決（OQ 裁決、REQ 採用、backlog 排序）目前寫在交接單 Reply、REQ 變更紀錄、backlog Notes，皆有 git commit。SendMessage 內容只存在 session 紀錄（推測：本機 jsonl，不進 git），無法作為 REQ 的裁決來源。
- **驗收判定：** `docs/acceptance/<ID>.md` 的 `## PM 判定` 與末行 `ACCEPTANCE PASS／FAIL` 是 git 紀錄。判定依據（qa 報告、backlog 狀態）須能被他人核對。這點與 inbox 相容，與 SendMessage 不相容。
- **裁決紀錄：** 同一裁決可能需要同時寫入交接單、backlog、REQ、驗收檔。通知通道換了，這四處仍要寫，成本不會減少。
- **送錯對象風險：** `ListAgents` 的 session 名稱是自動產生的對話標題，清單含 23 個 session，且包含其他專案（chat 事實 1）。PM 無法僅憑名稱確認收件人是 lead 還是其他角色。現況以 pane ID（wD:pT、wD:p18 等）與固定交接單路徑定位，較可靠。
- **誰能送：** 腳本（pump、監看、work_audit 相關）無法送 SendMessage（chat 事實 3）。若通知只能由 Claude session 發，推進器的催辦會斷。這是改用 SendMessage 的硬限制，不是偏好問題。

**四問回答**

1. **優缺點（PM 視角，聚焦裁決與驗收相關項目）**

| 項目 | 現況（交接單＋herdr） | SendMessage | inbox |
|---|---|---|---|
| 裁決可稽核（git） | 有 | 無（推測） | 有（若 inbox 進 git） |
| 離線／session 重啟 | 交接單持久；herdr 通知若 pane 忙碌的送達未查證 | 未查證（對方 /clear 後的行為未驗） | 持久，收件者重啟後可讀 |
| 誰能送 | 任何 shell、腳本、Claude | 僅 Claude session | 任何程序（寫檔即可） |
| 收件者定位 | pane ID＋固定路徑 | 自動名稱，易混淆 | 角色目錄，明確 |
| 防護 hook 覆蓋 | 覆蓋（兩支 guard） | 不覆蓋 | 需新增規則 |
| 稽核工具 | work_audit 可用 | 需重寫 | 需重寫，但檔案可讀 |
| 順序與重複 | 單檔，人工判讀 | 無保證（推測） | 需自行加序號與已讀標記 |
| 並發寫入 | 各角色寫同一 Reply 區，可能衝突 | 無共用檔 | 逐則檔案，衝突較少 |
| token | 收件者讀交接單 | 內容直接進對話 | 收件者需讀檔，成本與現況相近 |

2. **適用情境與併用：** 適合 inbox 的是「通知與待辦佇列」（例：「某單已更新」）；裁決、驗收、需求變更一律留在交接單。SendMessage 適合「角色間短問答、不產生裁決」的情境，且結論須回寫交接單。PM 認為併用可行，但不得讓 SendMessage 或 inbox 成為裁決來源。
3. **改用後解決的已發生問題：** 在 PM 的紀錄中沒有因 herdr 通知遺失而出包的事件。已知摩擦是 herdr prompt 的文字規則（禁反引號、只用絕對路徑），那是寫法問題，改通道不能解。所以**沒有**已發生的問題由改用解決。
4. **建議：** 維持現況。若要試，最小一步：只在 architect 主持的討論內，用 SendMessage 做「非裁決的即時問答」，所有結論寫回本單；不改任何 hook、腳本、規則檔。驗證方式：是否有結論未寫回交接單即為失敗。退回方式：停止使用，無需還原檔案。
   - 不建議 inbox 取代交接單；代價是要重寫 work_audit、兩支 guard、以及派工與驗收的流程文件，風險高於收益。

**推測（未查證，須由他人或實測確認）**
- SendMessage 對忙碌中的 session 是否排隊、是否打斷其輸出。
- `~/.claude/teams/session-*/` 目錄（chat 事實 4）的用途與 Claude Code 是否會讀取其中的 inbox。

**待 architect 彙整時回答的問題**
- SendMessage 的送達與離線行為若無實測，是否可以作為判斷的前提？建議先由 architect 或 sa 做一次最小實測（發一則、確認收件與重啟後的狀態），再進第二輪。

### 第二輪（pm，2026-12-26，已讀 architect「彙整」）

**總結：** 同意「維持現況」。R1、R2、D1、D4 同意；R3 不同意，指標需修正；R4 同意，附證據條件。上一輪我提議的最小實測，我撤回：architect 指出定址、防護、稽核三項缺點不依賴送達測試即成立，該判斷正確。

**查證（已執行，不採信彙整中未核對的數字）**
- `scripts/py/prompt_timeout.py`：**不存在**（`ls` 回 No such file）。R3 引用此腳本，目前不可執行。
- `docs/coordination/unexecuted-cmd.log`：**7810 行**。彙整寫「約 468 筆」，我未核對該數字的計算方式，不採信。
- `reference/handoff.md` 第 6 行「送訊息」只寫 `herdr agent prompt <pane> "<訊息>"`，**沒有 `--wait`** 相關條文。R2 要新增。
- `work_audit.py` 的進展證據包含「單本身的更新（mtime）」（已查證：scripts/py/work_audit.py 第 19 行）。這支持 D1 的判斷。

**逐點表態**

- **R1 同意。** 裁決、派工、驗收的正本留在交接單，PM 不受影響。
- **R2 同意，附兩點條件。**
  1. `timeout` 不重送、不記 FAILED，我同意。但 PM 裁決通知若回 `timeout`，收件方可能沒看到。PM 的補救機制是 work_audit 的 STALE 判定，所以 R2 須寫明：PM 發出裁決或派工後，若回 `timeout`，單上要標「通知狀態未確認」，讓稽核能看見，而不是靜默。
  2. `agent_blocked`「寫在單上，之後再送」：須指定由誰再送、多久後再送。沒指定，就會變成沒人送。建議由寄件角色（不是 PM）在下次巡檢時重送，並把重送結果寫回單上。
- **R3 不同意。** 理由：
  - 指標「`timeout` 次數接近 0」量到的是 R2 自己改變的分類。R2 生效後 `timeout` 會被重新標示或不記錄，次數下降是定義造成的，不代表送達改善。
  - 腳本不存在，驗證無法執行。
  - 改提議：以「生效日後的漏送與誤判」計：(a) `unexecuted-cmd` guard 的誤判件數（即真的有送卻被判為沒送，這正是 lead 指出的問題）；(b) 生效後 work_audit 判 STALE 的交接單中，屬於「通知未確認」而實際對方未動作的件數。退回條件：(a) 或 (b) 高於生效前同期基準。基準由 architect 在 R2 生效前先算出，寫進本單。
- **R4 同意，附證據標準。** 「確認由通道造成的遺失或送錯」須同時滿足：(1) 交接單已寫入；(2) 目標 pane 的紀錄或收件方的回覆顯示未收到；(3) 重送後仍無回應，或收件方明確回報。只有 (1)、(2) 不足以判定通道問題，因為也可能是收件方忙碌。

**D1（lead 指定回覆）：同意 `--wait` 規則，不同意「記到 Reply」以外的替代方案。** 理由：PM 也需要稽核不被通知行為改寫。`completion_seq` 是 pane 狀態計數，不是讀取證據；若寫進 Reply，`work_audit` 的 mtime 會把卡住的單算成有進展，這與 PM 的稽核依據衝突。

**D2 同意：** 有摩擦，不是通道遺失。依彙整的數字 232／248 已送達（未核對），我採「摩擦」的分類。

**D3、D4 同意。** 不試 SendMessage；不建 inbox 待辦佇列。

**需要 architect 在結論處理的一點：** R3 的基準值與 R2 的「通知狀態未確認」標示格式，兩者都要有人負責，建議寫進 `reference/handoff.md`，並由 coordinator 依 AGENTS.md 規則（改流程時同一 commit 更新 reference）落地。PM 不寫這兩處的實作。

**狀態：** Done

### 工作歸屬稽核回覆（pm，2026-12-26 05:05）
- **逐項處理：** 催辦來自衍生單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PROC-msg-channel-sa.md`。sa 第二輪明文「本輪不需 PM 裁決」；該單的「若 PM 仍要試」僅為選項說明，PM 不試（見第二輪 D3）。
- **派出：** 無。PM 未派出新的交接單。
- **待 architect：** 結論尚未寫入主單；PM 等待結論，不需 PM 動作。
- **Done：** PM 無待辦。

