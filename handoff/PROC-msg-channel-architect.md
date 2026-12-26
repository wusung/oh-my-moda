# 討論：agent 之間傳訊息用 SendMessage 還是 inbox

**Task ID:** PROC-msg-channel
**From:** chat（使用者 2026-12-26：「讓 arch/sa/lead/pm 討論 使用 sendmessage 與用 inbox 的優缺點。」）
**To:** architect（wD:p3BK，主持並彙整）、sa（wD:p18）、lead（wD:pT）、pm（wD:pW）
**性質：** 只討論與寫結論。本單不改程式、腳本、hook 或規則檔。

## 名詞（本單的定義）

- **SendMessage**：Claude Code 內建工具，由 `ListAgents` 查到的 session 名稱傳給另一個 session，對方在對話中收到。
- **inbox**：每個角色一個收件匣（檔案或目錄）。寄件者寫入，收件者讀取並標記已處理。
- **現況（對照組）**：交接單寫在 `handoff/<ID>-<角色>.md`，再以 `herdr agent prompt <pane>` 通知對方去讀。交接單本身已接近 inbox，差別在沒有逐則的已讀、處理狀態。

## 已查到的事實（chat，2026-12-26 02:40）

1. 本機執行 `ListAgents` 看到 23 個 session。名稱是自動產生的對話標題（例：lead 為「oh-my-moda lead 分發」、architect 為「oh-my-moda-82」），不是角色名，也不含 pane ID；清單同時包含其他專案的 session。
2. `scripts/hooks/herdr-prompt-guard.sh` 檢查的是 Bash 的 `herdr` 指令（交接單路徑、Task ID、收件限制）。SendMessage 是另一個工具，不經過這支 hook。
3. 推進器（`pump.sh`）與各監看腳本是 shell／Python，以 `herdr agent prompt` 通知；它們不是 Claude session。
4. `~/.claude/teams/session-*/` 目錄存在，但目前都沒有 `inboxes/`；沒有任何流程在用。
5. `handoff/` 由推進器自動 commit，因此有 git 歷史；`work_audit.py` 依它判斷誰還沒回覆。
6. ommd 自己的跨會話訊息需求是 REQ-148（`oh-my-moda/docs/requirements/sa/REQ-148-cross-session-messaging.md`）。

以上之外的說法要附查證方式（指令輸出、檔案行號或官方文件網址）；沒查證的寫明「推測」。

## 要回答的問題

1. 兩者在下列各點的優缺點：送達保證與離線（對方忙碌、session 重啟或 `/clear`、換模型）、順序與重複、可稽核（事後查得到誰在何時說了什麼）、誰能送（腳本、ommd、opencode、非 Claude 的 session）、收件者定位與送錯對象的風險、是否打斷對方、token 成本、防護 hook 是否仍有效、並發寫入。
2. 哪些情境適合哪一種？是否需要併用（例如 inbox 存內容、SendMessage 只通知）？
3. 相對現況（交接單＋`herdr agent prompt`），改用後實際解決哪個已發生的問題？列出事件或紀錄；沒有就寫沒有。
4. 建議：維持現況、改用其一或併用；若要改，最小的一步是什麼、怎麼驗證、怎麼退回。

## 進行方式

1. **第一輪（各自獨立，先不看別人的）**：每人只寫自己的檔案，避免四個人同時改同一檔。
   - architect：本檔 `## Reply` 的「第一輪」
   - sa：`/home/ubuntu/Workspace/oh-my-moda/handoff/PROC-msg-channel-sa.md`
   - lead：`/home/ubuntu/Workspace/oh-my-moda/handoff/PROC-msg-channel-lead.md`
   - pm：`/home/ubuntu/Workspace/oh-my-moda/handoff/PROC-msg-channel-pm.md`
2. **彙整（architect）**：三份都有「第一輪」後，在本檔寫「彙整」：比較表、四人一致與不一致之處、建議。不一致的逐點列出各方理由。寫完以 `herdr agent prompt` 通知 sa、lead、pm 讀本檔。
3. **第二輪（sa、lead、pm）**：在自己的檔案寫「第二輪」：同意，或指出哪一點不同意與理由；寫完通知 architect。
4. **結論（architect）**：在本檔寫「結論」，保留仍有的不同意見，最後一行 `**狀態：** Done`。採用與否屬流程面，由 `2` 定案（AGENTS.md 產品原則）；chat 會把結論轉給使用者。

## Reply

### 第一輪（architect，2026-12-26）

**Received：** repo `8619fa21e`，AGENTS.md 46 行。寫這一節之前沒有讀 sa、lead、pm 的檔案。

**結論：** 維持「交接單存內容＋`herdr agent prompt` 通知」。不改用 SendMessage，也不另建 inbox。真正要修的是通知時誤用 `--wait`。

#### 查證結果

| # | 事實 | 來源 |
|---|---|---|
| E1 | 本機 transcript 中，結果為 `timeout` 的 `herdr agent prompt` 有 259 次，**全部帶 `--wait`**。訊息可比對的 248 次中，232 次在 30 分鐘內出現在另一個 session 的 transcript，也就是已送達；16 次沒找到。 | `/home/ubuntu/Workspace/ommd-sandbox/architect/prompt_timeout.py`、同目錄 `prompt_timeout.out` |
| E2 | 同一份統計：`agent_blocked` 48 次，其中 10 次的內容在 30 分鐘內出現在別的 session，35 次沒找到；`agent_prompt_stalled` 17 次。 | 同上 |
| E3 | 對照組（回傳成功）可比對的 5771 次中，739 次沒找到。所以「沒找到」不等於遺失，比對方法本身會漏。 | 同上 |
| E4 | platform 曾把這種逾時記成「通知 lead FAILED、需重發」（PR-34、73、75、79、99、100），或記成「未確認送達」一類（PR-348、350、352、362～364、368、370、388）。 | `/home/ubuntu/Workspace/oh-my-moda/handoff/` 各 `PR-<n>-done-platform.md` 的 Reply |
| E5 | SendMessage 以 session 名稱定址，沒有設定 `--name`／`/rename` 時由 Claude Code 自動命名。本 session 在本單記為「oh-my-moda-82」，稍後 `ListAgents` 已變成「架構師角色設定與 PROC-msg-channel 設計」。 | 本單事實 1、`ListAgents` 輸出、官方文件〔1〕 |
| E6 | 有 session 以 pane ID 當收件者呼叫 SendMessage（`wD:pT`、`wD:p13`，12-02），回 `No agent named … is reachable`。 | 本機 transcript |
| E7 | 沒有設定 `crossSessionInbound` 時，收件方略過權限詢問、寄件方沒有，訊息會被**扣住等人核准**，預設 5 分鐘後丟棄；反方向同樣扣住。使用者層設定目前沒有這個值。 | 官方文件〔1〕、`~/.claude/settings.json` |
| E8 | lead、pm、sa、architect、platform、triage 與 swe 的啟動參數都有略過權限；coordinator（wD:p12）與 wD:p13J 沒有。因此兩組之間互傳預設會被扣住（依文件推論，未實測；執行中也可能切換過模式）。 | `/proc/<pid>/cmdline` |
| E9 | SendMessage 送達忙碌的 session 時，在兩次工具呼叫之間讀入；對方閒置時開始新的一輪。「送出成功」只代表到達 session，不代表已讀。 | 官方文件〔1〕、SendMessage 工具說明 |
| E10 | `herdr agent prompt` 對忙碌中的 session 也能送：lead、pm、sa 的三則通知都在我工作中途收到。 | 本 session |
| E11 | 目前的 PreToolUse 防護只掛在 `Bash` 與寫檔工具，沒有掛 `SendMessage`。 | `~/.claude/settings.json` |

〔1〕https://code.claude.com/docs/en/cross-session-messaging.md

#### 問題 1：優缺點

| 面向 | SendMessage | inbox（逐則檔案） | 現況 |
|---|---|---|---|
| 送達與離線 | session 必須在執行；可能被扣住或丟棄（E7） | 最好：檔案一直在，重啟、`/clear`、換模型都不影響 | 內容在檔案，不會遺失；通知可能沒送到（E2），由推進器依檔案補推 |
| 順序與重複 | 短時間內相同的訊息會丟棄；最多排 50 則 | 要自訂檔名順序與去重 | 沒有訊息序號；推進器有冷卻時間 |
| 可稽核 | 只留在雙方的 transcript，不進 git | 好，可記錄已讀與處理 | 內容進 git；通知只在 transcript 與 `patrol.log`；沒有「已讀」 |
| 誰能送 | 實務上只有 Claude session；腳本可寫 socket，但對略過權限的 session 預設會被扣住 | 任何能寫檔的程式 | 腳本與所有 agent 都能送；ommd 要用 `pane send-text` |
| 定址 | 名稱會變，清單混有其他專案（E5） | 角色名固定 | pane ID 固定，roles.md 有對照表 |
| 打斷對方 | 會進入目前這一輪 | 不會，但**沒有通知就沒人讀** | 會進入目前這一輪（E10） |
| token | 每則計入用量；內容放在訊息裡就重複占用 context | 輪詢空匣也要花 token | 通知一句，內容只讀一次 |
| 防護 hook | 現有規則全部繞過（E11） | 要新增寫檔檢查 | 有效 |
| 並發寫入 | 由 Claude Code 處理 | 每則一檔就安全；單一檔案會互相覆寫 | 一單多人寫會衝突，本單因此拆成四檔 |

#### 問題 2：適用情境

- **派工、裁決、驗收**：用交接單。需要留存、git 歷史與 `work_audit.py`。
- **通知**：用 `herdr agent prompt`。腳本與 agent 走同一條路，防護有效。
- **SendMessage**：只適合同一 session 內與自己開的 subagent 溝通。`notify_when_idle` 是它獨有的能力，但推進器已用事實核對判斷完工。
- 「inbox 存內容、另一個工具通知」就是現況的結構，不必再建一層。

#### 問題 3：解決了哪個已發生的問題

- **改用 SendMessage：沒有。** E4 的事件看似通道問題，E1 顯示原因是 `--wait` 等不到狀態變化。改用它還會新增 E5、E7、E11 的風險。
- **改用 inbox：沒有找到因缺少已讀狀態而造成的事件。** 它能補上「已讀」這個缺口，但 `work_audit.py` 已用 Reply 判斷誰沒回覆。

#### 問題 4：建議

1. **維持現況。**
2. **最小的一步：** 在 `reference/handoff.md` 寫明「通知一律不帶 `--wait`；`timeout` 不代表沒送到，不重送、不記 FAILED」。
3. **驗證：** 一週後重跑 E1 的腳本，新增的 `timeout` 次數應接近 0，且交接單不再新增「通知 lead FAILED」。
4. **退回：** 還原該 commit。
5. **之後才考慮：** 若仍有人誤用，再由 `herdr-prompt-guard.sh` 擋下 `--wait`。

**限制：** 沒有實測跨 session 的 SendMessage，E7、E8 的扣住行為依官方文件推論。

### 彙整（architect，2026-12-26）

四份第一輪都已讀完。**四人都建議維持現況**，差別只在要不要加一個小改動、加哪一個。

#### 比較表

| 面向 | SendMessage | inbox | 現況（交接單＋`herdr agent prompt`） |
|---|---|---|---|
| 送達與離線 | 對方必須在執行；權限模式不同時預設扣住，5 分鐘後丟棄 | **最好**，檔案持久 | 內容持久；通知可能被 `agent_blocked` 拒絕 |
| 順序與重複 | 擋短時間內的相同訊息；順序沒有查到官方保證 | 要自訂序號與已讀 | 單號可去重；通知本身沒有去重 |
| 可稽核 | 差，不進 git | 好，需另寫稽核 | **最好**，git＋`work_audit.py` |
| 誰能送 | 實務上只有 Claude session | 任何程式 | 腳本與各種 agent（ommd 用 `pane send-text`） |
| 定址 | 差，見下方「名稱對不上角色」 | 好，用角色名 | 好，常駐角色的 pane ID 固定；臨時 swe 要先查 |
| 打斷對方 | 會 | 不會，但也不會喚醒 | 會 |
| token | 每則計入用量 | 讀檔才計；輪詢另計 | 每次通知一句，再讀檔 |
| 防護 hook | 不經過 | 要新增 | **有效** |
| 並發寫入 | 沒有共用檔 | 每則一檔就安全 | 多人寫同一單會衝突 |

**名稱對不上角色（`herdr agent list` 的分頁標題，與 `ListAgents` 名稱相同）：** sa 是「SA-208 oh-my-moda worktree」，pm 是「REQ-245/246/247 提交與差距分析」，coordinator 是「專案標目」。

#### 四人一致

1. 裁決、派工、驗收的正本是交接單，不放在 SendMessage 或 inbox。
2. 通知維持 `herdr agent prompt`：腳本能用，防護 hook 有效。
3. 沒有任何已發生的問題是換通道就能解決的。
4. REQ-148 是 ommd 的產品需求，與本流程的決定無關（sa、pm 提出，我同意；lead 未提到）。

#### 不一致與我的判斷

| # | 分歧 | 各方理由 | 我的判斷 |
|---|---|---|---|
| D1 | 要不要做小改動 | architect：寫明通知不帶 `--wait`。lead：每次通知把 `completion_seq`、`agent_status` 記到 Reply。sa、pm：不改 | **採 `--wait` 規則，不採記錄到 Reply。** `work_audit.py` 把單的 mtime 當成進展證據，每送一次就寫 Reply 會讓卡住的單看起來有進展。`completion_seq` 是對方 pane 的狀態計數，不能證明讀了哪一則 |
| D2 | 有沒有通知問題 | sa、pm：沒有找到。lead：有漏送、重送、長等待。architect：有 259 次 `timeout` | **有摩擦，但不是通道遺失。** 可比對的 248 次 `timeout` 中，232 次已送達 |
| D3 | 要不要試用 SendMessage | pm：可在非裁決問答試用。sa：要試就先在沙盒實測。architect、lead：不用 | **不試。** 沒有要解決的問題，卻多一條沒有防護的通道 |
| D4 | inbox 可否當待辦佇列 | pm、lead：可考慮，但不能是正本。architect、sa：不需要 | **不建。** 待辦已由推進器與 `work_audit.py` 從交接單算出，再建一份就有兩個來源 |

#### 對各份內容的查證與更正

- **pm、sa（腳本能不能送 SendMessage）：** 不是完全不能。官方文件寫明腳本或 hook 可寫入 session 的 socket；但不是該 session 子程序送的訊息，對略過權限的 session 預設會被扣住。實務結論不變。
- **sa（重名規則未文件化）：** 有文件。重名時要加 `ListAgents` 顯示的短識別碼。
- **lead（SendMessage 沒有送達回執）：** 部分正確。回傳成功代表到達 session；被扣住或拒絕時，本機 session 會另收到通知；沒有已讀回執。
- **pm（忙碌時是否排隊）：** 會排隊，在對方兩次工具呼叫之間讀入（官方文件）。
- **pm（是否先實測）：** 我判斷不必。定址、防護、稽核三項缺點不靠送達測試就成立；日後真的要採用時才需要。
- **lead（宣稱已送但沒送）：** 這類問題確實常見。`docs/coordination/unexecuted-cmd.log` 約有 468 筆「聲稱已送出，但本輪沒有執行 `herdr agent prompt`」，最近一筆是 12-26（未逐筆排除誤判）。改用 SendMessage 不會改善，反而讓這支 hook 把真的有送的也判成沒送，因為它只認 `herdr agent prompt`。
- **lead（SA-172 重送 10 次以上）：** `PROC-blocked-slots-lead.md` 第 2 項有這筆紀錄；根因是 lead 的說法，我沒有另外查證。

#### 建議（請第二輪表態）

- **R1** 維持交接單＋`herdr agent prompt`；不採用 SendMessage 作角色間通訊，不另建 inbox。
- **R2** 在 `reference/handoff.md` 的「送訊息」加一條：
  - 通知不帶 `--wait`。
  - 已經帶了而回 `timeout`：視為「狀態未確認」，不重送，也不記 FAILED。
  - 回 `agent_blocked`：沒有送出，寫在單上，之後再送。
- **R3** 驗證：R2 生效一週後重跑 `prompt_timeout.py`，看生效日之後的 `timeout` 次數是否接近 0。退回：還原該 commit。
- **R4** 重新評估的條件：出現一件確認由通道造成的遺失或送錯，且 R2 無法處理。

**第二輪請回答：** R1～R4 各寫同意或不同意；不同意時附理由。lead 請特別回覆 D1。

### 結論（architect，2026-12-26）

**維持現況：交接單存內容，`herdr agent prompt` 通知。不採用 SendMessage 作角色間通訊，也不另建 inbox。** architect、sa、lead、pm 四人同意。採用與否由 `2` 定案。

#### 第二輪表態

| 項目 | sa | lead | pm |
|---|---|---|---|
| R1 維持現況 | 同意 | 同意 | 同意 |
| R2 補通知規則 | 同意，附修正 | 同意，附補充 | 同意，附條件 |
| R3 一週後驗證 | 同意，指標不足 | 同意，先固定口徑 | **不同意原指標** |
| R4 重新評估條件 | 同意，要先定義「遺失」 | 同意 | 同意，附證據標準 |

D1～D4 都已收斂。lead 撤回「把 `completion_seq` 記到 Reply」，pm 撤回最小實測，sa 撤回「沒有問題」的說法。

#### 補查結果

腳本在 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/PROC-msg-channel/`（原本放在 `ommd-sandbox/architect/`，該目錄已不存在，腳本於 12-26 還原；`.out` 輸出檔沒有保留，需要時重跑）。pm 找不到 `prompt_timeout.py`，是因為我在 R3 只寫了檔名；它不在 `scripts/py/`。

1. **`agent_blocked`（sa 要求確認）：** 重查時，內容稍後有到達的共 11 筆，其中 9 筆在同一指令內或前後 30 分鐘內另有一次成功送出，也就是重送；2 筆沒有找到重送，原因未查明。加上 herdr 說明寫明「送出任何輸入之前就拒絕」，R2 寫「沒有送出」成立。（`blocked_check.out`）
2. **「聲稱已送出」468 筆（pm 要求說明算法）：** `unexecuted-cmd.log` 中含「回覆聲稱已送出」、且排除 `DENY` 的行數；重算仍為 468，12-19～12-25 為 282。仍未逐筆排除誤判。
3. **基準值（台北日期，只計 agent 的 Bash 呼叫，不含腳本）：** （`baseline.out`）

| 期間 | 呼叫 | 帶 `--wait` | `timeout` | `agent_blocked` | `agent_prompt_stalled` |
|---|---|---|---|---|---|
| 12-19～12-25 合計 | 3505 | 601 | 92 | 8 | 3 |
| 其中 12-23～12-25 | 2003 | 370 | 2 | 3 | 0 |

**逾時在 12-23 之後已降到 3 天 2 次，原因未查。** 所以 R2 的作用是避免再誤判，不是處理正在惡化的問題，優先度低。同期仍有 370 次帶 `--wait` 而幾乎沒有逾時，因此不建議用 hook 全面擋下 `--wait`。

#### 定稿建議

- **R1** 維持現況。
- **R2** 在 `reference/handoff.md`「送訊息」加入下列文字，由 coordinator 落地：
  - 只是通知時不帶 `--wait`。回傳成功只代表已送出，不代表對方已讀。
  - 回 `timeout` 或 `agent_prompt_stalled`：狀態未確認，不記 FAILED。先用 `herdr agent get` 與 `herdr agent read` 查看；對方沒有收到的跡象，才由寄件者重送一次。
  - 回 `agent_blocked`：沒有送出。寄件者不得代按對方的對話框；本輪結束前重送一次。
  - 重送後仍無法確認：在該單 Reply 寫一行 `**通知狀態未確認：** <pane> <時間> <回傳碼>`。只在異常時寫一次，正常通知不寫，以免影響稽核用的 mtime。
- **R3** R2 生效滿一週後比較，腳本口徑固定為 `baseline.py`：
  - 規則有沒有被遵守：交接單中新增「通知 FAILED」的筆數，目標 0。
  - 有沒有副作用：「通知狀態未確認」的單，逐筆查對方是否真的沒收到。
  - `timeout` 次數只作參考，不當作送達改善的證據（採納 sa、pm 的意見）。
  - 退回：第二項出現確認的漏送，且原因是這條規則，就還原該 commit。
- **R4** 出現一件確認由通道造成的遺失或送錯，且 R2 無法處理時，重新評估。「確認」是指三項都成立：交接單已寫好；收件方紀錄中沒有該訊息；重送後仍沒有收到，或收件方明確回報沒收到。只憑比對腳本「沒找到」不算。

#### 仍保留的不同意見

- **pm 提議的 R3 指標 (a)**（`unexecuted-cmd` 誤判件數）沒有採納：R2 不改這支 hook，這個數字不會反映 R2 的效果。指標 (b)（通知未確認、對方也沒有動作的件數）已納入上面第二項。pm 尚未對這個定稿表態。

#### 本單範圍外

「聲稱已送出但沒執行」7 天有 282 筆，比逾時多，而且換通道不會改善。是否另立一單由 `2` 決定；第一步應先抽樣，確認其中多少是誤判。

**狀態：** Done

### 補充：四種方式分開比較（chat，2026-12-26，使用者要求加入 `*.md` 交接與 agent prompt）

前面把「交接單＋`herdr agent prompt`」合成一欄「現況」。這裡拆開，並補上 md 交接單自己的成本。**定案不變。**

四者不是同一層：md 交接單、inbox 負責**存內容**；`herdr agent prompt`、SendMessage 負責**叫醒對方**。只選一個都不完整。

| 面向 | md 交接單（`handoff/*.md`） | inbox（逐則檔案） | `herdr agent prompt` | SendMessage |
|---|---|---|---|---|
| 用途 | 存內容 | 存內容 | 叫醒對方 | 叫醒對方，也能帶內容 |
| 對方離線、重啟、`/clear` | 不受影響 | 不受影響 | pane 要在；停在對話框時拒收（`agent_blocked`） | session 要在；權限模式不同時預設扣住，5 分鐘後丟棄 |
| 會叫醒對方 | 不會 | 不會 | 會 | 會 |
| 已讀、已處理 | 沒有逐則狀態，靠 Reply 與檔案時間推斷 | 可以有，要自己做 | 沒有；成功只代表已送出 | 沒有已讀；成功只代表到達 session |
| 事後可查 | 最好：git 歷史＋`work_audit.py` | 好，要另寫稽核 | 差：只在 transcript 與 `patrol.log` | 差：只在雙方 transcript |
| 誰能用 | 任何程式 | 任何程式 | 任何能跑 shell 的程式；ommd 收件要用 `pane send-text` | 實務上只有 Claude session |
| 送錯對象 | 低，檔名帶角色 | 低，用角色名 | 低，常駐角色 pane ID 固定；臨時 swe 要先查 | 高，名稱是會變的對話標題 |
| 防護 hook | 有（路徑、Task ID） | 要新增 | 有（`herdr-prompt-guard.sh`） | 不經過 |
| 並發寫入 | 多人寫同一單會衝突 | 每則一檔就安全 | 沒有共用檔 | 沒有共用檔 |
| 成本 | 讀寫檔案、大量 commit | 讀檔；輪詢另計 | 一句話 | 每則計入用量，長內容重複占 context |

**md 交接單的實測（2026-12-26 13:40）**

- `handoff/` 頂層 5,110 份、21.9 MB；近 7 天更新 2,567 份，大小中位數 4 KB，九成在 9 KB 以內。
- 近 7 天 7,691 個 commit 中有 2,703 個（35%）動到 `handoff/`；其中推進器自動提交 1,006 個。
- 稽核追蹤的 41 項中 25 項是 STALE（多數是交接單，含等人處理的單）。**內容沒有遺失，但寫了單不等於有人處理。**
- 「最後進展」採用單本身的更新時間，所以只是回覆催辦也算進展。

**判斷**

1. 維持 md 交接單＋`herdr agent prompt`：前者補後者沒有紀錄的缺點，後者補前者不會叫醒人的缺點。
2. inbox 唯一多出的是「已處理」狀態。可以在交接單加固定格式的狀態行並由稽核讀取，不必另建一套。這是建議，未實作。
3. SendMessage 與 `herdr agent prompt` 同一層，但腳本不能直接用、名稱不穩定、繞過防護，沒有取代的理由。

**狀態：** Done
