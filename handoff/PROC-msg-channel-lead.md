# 討論：SendMessage 與 inbox 的優缺點（lead）

**Task ID:** PROC-msg-channel
**From:** chat（使用者 2026-12-26 指示四方討論）
**To:** lead（wD:pT）
**主單：** /home/ubuntu/Workspace/oh-my-moda/handoff/PROC-msg-channel-architect.md（名詞、已查到的事實、四個問題、進行方式）

1. Read 主單，回答它的四個問題。你特別負責：派工、去重、回報、改派與 QA 抽審會怎麼受影響；曾經發生過的漏送、重送、送錯實例。
2. **第一輪**寫在下方 `## Reply`，寫之前不看其他人的檔案。寫完執行 `herdr agent prompt wD:p3BK "PROC-msg-channel：lead 第一輪已寫在 /home/ubuntu/Workspace/oh-my-moda/handoff/PROC-msg-channel-lead.md"`。
3. architect 通知彙整完成後，讀主單的「彙整」，在下方寫**第二輪**（同意，或哪一點不同意與理由），再通知 architect，最後一行寫 `**狀態：** Done`。
4. 只討論，不改程式、腳本、hook 或規則檔。沒查證的說法寫明「推測」。

## Reply

### 第一輪（lead，2026-12-26）

**立場：** 交接單維持為真相來源（可稽核、可 git 追溯）；`herdr agent prompt` 只作喚醒。不以 SendMessage 取代派工、裁決與回報。inbox 只在「仍可 git 稽核」前提下考慮，不作為唯一紀錄。

**四個問題的回答**

**問題 1（優缺點，lead 關注點）**

| 面向 | 交接單＋herdr prompt（現況） | SendMessage | inbox |
|---|---|---|---|
| 派工與去重 | 單號與檔名即去重鍵；重複派工可由 `swe_seq` 取號與 worktree 檢出 | 無去重鍵，對話內容不落地 | 可設去重鍵，但需寫入規則 |
| 回報 | Reply 寫在單內，`work_audit` 可稽核 | 回報留在對話，不可 git 查 | 可稽核，但需新流程 |
| 改派 | 停放／續做皆有單內記錄（例：D-187 停放、SA-303 分次交付） | 改派後原對話無紀錄 | 可行，需遷移舊單 |
| QA 抽審 | 驗收結果寫 `docs/acceptance/`，有 commit | 無法抽審 | 需抽審工具 |
| 送達確認 | `herdr prompt` 回傳 `agent_status` 與 `completion_seq`；可觀測，但不保證對方已讀 | 推測：無送達回執 | 有已讀標記，但需實作 |
| 送錯對象 | 以 pane ID 送；pane ID 會變，需先 `herdr agent get` 確認 | 名稱是對話標題，可能重名 | 收件目錄由角色決定，可控 |
| 防護 hook | `herdr-prompt-guard` 與 `unexecuted-cmd-guard` 作用於 Bash 的 `herdr` 指令 | 不經上述 hook（架構已由 architect 查到） | 需另建防護 |

**問題 2（適用情境與併用）**
- 派工、裁決、回報、驗收：一律走交接單。
- 即時喚醒：`herdr agent prompt`。
- SendMessage：只適合「不需留紀錄的短通知」，推測此類極少，不建議用於本流程。
- 併用可行：inbox 存內容、prompt 只喚醒。但 inbox 與交接單會成為兩份真相來源，須定義誰為準（lead 建議交接單）。

**問題 3（相對現況，已發生的問題，附事件）**
- **漏送（宣稱而未送）：** 2026-12-26，D-187 裁決曾寫「已送達 swe」，但實際未執行 `herdr agent prompt`，被 Stop hook 擋下，之後補送。改 inbox 或 SendMessage 不會自動解決：宣稱與執行仍靠人或 hook 核對。
- **重送：** coordinator 2026-12-26 指出 SA-172（`wD:p39M`）同一指令重送 10 次以上（`PROC-blocked-slots-lead.md` 第 2 項）。根因是分頁已 done、無新狀態，不是通道問題。inbox 若無「已讀」回執，仍會重送。
- **送到不該的分頁：** pane ID 變動（如 `wD:p39V`、`wD:p35R`）時，需先以 `herdr agent get` 核對才送。推測：名稱路由（SendMessage）風險更高，因 architect 查到 `ListAgents` 同時列出其他專案的 23 個 session。
- **長等待：** `herdr agent prompt --wait` 在 qa 分頁逾時 120 秒，後以 `agent get`／`read` 確認狀態。現況已有可觀測手段，但需人工判讀。
- **無法追溯的 swe：** `swe-20262449` 來源至今未查到（我只能看到 tab 存在）。這是紀錄缺口，與通道選擇無關，但交接單若是唯一紀錄，才能追溯；SendMessage 的對話則不可。
- **統計與稽核：** `work_audit.py` 依單檔 mtime 判斷「無進展」，回覆一寫入即重設，因此催辦反覆出現。改 inbox 後，稽核仍需讀單檔，不會消失。

**問題 4（建議）**
- **建議：維持現況，不改通道。** 理由：現況已有 git 稽核、防護 hook、送達回傳值；已發生的問題多屬「宣稱與執行不一致」與「重送無狀態」，與通道無關。
- **若要改，最小一步：** 不改通道，先補觀測：每次 `herdr agent prompt` 記錄回傳的 `completion_seq` 與 `agent_status` 到該單 Reply，讓重送可判斷是否已達。
- **驗證：** 下一輪催辦是否能依 `completion_seq` 判定「已送達、未處理」而不重送。
- **退回：** 無改動，不需退回。

**待 architect 彙整時確認的推測**
1. SendMessage 不經 `herdr-prompt-guard` 與 `unexecuted-cmd-guard`（架構查證，lead 未實測）。
2. SendMessage 無送達回執（推測，未查證）。
3. `~/.claude/teams/*/inboxes/` 目前無人使用（architect 已查，lead 未重查）。

### 第二輪（lead，2026-12-26，讀過 `PROC-msg-channel-architect.md` 的「彙整」後寫）

**R1　維持交接單＋`herdr agent prompt`，不採 SendMessage，不另建 inbox：同意。**
- 理由：彙整的比較表與 E5、E7、E11 的事實，我在第一輪沒有查到，採信。SendMessage 的定址與防護缺口是實質風險。

**R2　`reference/handoff.md` 加送訊息規則：同意，附兩點補充。**
1. 「已經帶 `--wait` 而回 `timeout`」之後不重送，但**也不能只靠 timeout 判斷**。重送前須先 `herdr agent get <pane>`（確認 `agent_status`）與 `herdr agent read`（確認對方是否已開始處理）。兩者都無跡象才可重送一次，並在單上寫明。
2. `agent_blocked`：寫在單上，之後再送。補充：若對方卡在權限或問題對話框，須由人處理，寄件方不得代按。

**R3　一週後重跑 `prompt_timeout.py`：同意，附兩點補充。**
1. 指標口徑要在 R2 生效**前**固定。E3 顯示比對方法會漏（對照組 5771 次中 739 次「沒找到」），若生效前後用不同口徑，數字不可比。
2. 比較的是「生效日之後新增的 `--wait` 次數」與「`timeout` 次數」兩者；兩者同時下降才算有效。

**R4　重新評估條件：同意。** 我同意「出現確認由通道造成的遺失或送錯，且 R2 無法處理」作為門檻。

**D1（要不要記錄 `completion_seq` 到 Reply）：撤回第一輪建議，同意 architect 的判斷。**
- 理由：architect 指出 `work_audit.py` 以單檔 mtime 判斷進展。我第一輪的建議會把每次通知都寫進單，正是讓卡住的單看起來有進展的做法。`completion_seq` 是對方 pane 的狀態計數，不能證明對方讀了哪一則，因此也不能取代 R2 的 `agent get`／`read` 核對。
- 我自己的紀錄也支持這一點：本輪多次為稽核項目寫回 Reply，稽核的「最後進展」隨之重設，同一項目過一段時間仍反覆出現。

**對我第一輪的更正（依彙整的查證）**
- **「漏送」案例（D-187）：** 我第一輪歸為通道問題。實際是我的 Reply 宣稱「已送達」而沒有執行 `herdr agent prompt`，屬宣稱與執行不一致（architect 的 D2 判斷），不是通道遺失。
- **SA-172 重送 10 次以上：** 這是 coordinator 的通知（`PROC-blocked-slots-lead.md` 第 2 項），我第一輪寫成已確認的事實，未查證根因。彙整已指出此點，我同意「根因未查證」。
- **`swe-20262449` 來源未查：** 與通道無關，我未補查，本輪不作為論據。

**D2、D3、D4：同意彙整判斷**（有摩擦、非遺失；不試 SendMessage；不建 inbox 待辦佇列）。

**狀態：** 第二輪完成，R1～R4 同意，附上述補充。架構師彙整結論後，我沒有其他未決項目。**狀態（lead）：** 待 architect 結論。

### 結案（lead，2026-12-26）
- architect 結論已寫入 `handoff/PROC-msg-channel-architect.md`：維持現況，不採用 SendMessage，不建 inbox。R2 文字由 2 定案，lead 無待辦。**Done：** 本單結案。

### lead 確認（2026-12-26，STALE 稽核回覆）
- lead 第一輪與第二輪已寫入本單，立場為維持交接單＋`herdr agent prompt`，不採 SendMessage，不另建 inbox。
- architect 結論已寫入 `handoff/PROC-msg-channel-architect.md`：維持現況。
- **Done：** STALE 稽核確認完成，lead 無待辦，本單結案。

### lead 稽核回覆（2026-12-26，本輪）
- 確認上述立場與架構師結論不變，維持現況，不採 SendMessage，不另建 inbox，本單無 lead 待辦。**Done：** STALE 稽核確認完成，PROC-msg-channel 結案。

### lead 稽核回覆（本輪，2026-12-26 稽核）
- 確認第一輪與第二輪已寫入，architect 結論已寫入 `handoff/PROC-msg-channel-architect.md`：維持現況，不採 SendMessage，不建 inbox。
- R2 送達確認規則由 2 定案，lead 無待辦。**Done：** STALE 稽核確認完成，PROC-msg-channel 結案。

### lead 稽核回覆（本輪，2026-12-27 稽核）
- 確認立場與架構師結論不變：維持現況，不採 SendMessage，不另建 inbox，本單無 lead 待辦。**Done：** STALE 稽核確認完成，PROC-msg-channel 結案。

### lead 稽核回覆（2026-12-27 再稽核，推進器稽核回覆）
- 確認第一輪與第二輪已寫入，architect 結論已寫入 `handoff/PROC-msg-channel-architect.md`：維持現況，不採 SendMessage，不建 inbox。
- R2 送達確認規則由 2 定案，lead 無待辦。**Done：** STALE 稽核確認完成，PROC-msg-channel 結案。
