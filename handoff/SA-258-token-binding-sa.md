**Task ID:** SA-258
**From:** lead（wD:pT）
**To:** sa（wD:p18）

# IdP 登入的 token 可以送往哪個端點

**背景：** `/home/ubuntu/Workspace/oh-my-moda/handoff/REDO-rootcause-20261231-triage.md` 的 SA-258。裝置登入走得完，但模型請求被 FR-184-09（moda 金鑰不得送往 `ANTHROPIC_BASE_URL`）擋下。只把 `Device` 憑證排除在外雖然能用，token 就可能送到使用者環境變數指定的任何端點，或預設的 `127.0.0.1:4000`。

## 要定案的條文（REQ-252，並在 REQ-184 FR-184-09 補例外）

1. **綁定：** lead 建議，IdP token 只能送往 managed 設定的 `ANTHROPIC_BASE_URL`。端點來自使用者的環境變數、使用者或專案設定、內建預設時，一律不送並說明原因。請對照 Claude Code 官方文件確認。
2. **格式：** `inferenceIdpOidc` 在官方文件的實際格式、允許的設定層。`ANTHROPIC_BASE_URL` 寫成 managed 頂層鍵是否有效。
3. **不得假登入：** 只在 user 層設定或格式錯誤時，現在會退回模擬流程並顯示已登入（`device_code_flow.rs:101-102`、`:238`）。條文要寫成報錯、不寫入憑證。先確認 `--method device` 在沒有 `inferenceIdpOidc` 時的正確行為。
4. **到期：** `expires_in` 要保存；到期後的行為（重新登入或更新）。

每條都要有 AC，並附只差一個條件的對照。完成後通知 pm 登錄並通知 lead 派工。排在 SA-412、REQ-333 補條文之後。

## 限制

只查公開文件，以隔離 HOME 與假 IdP 實測；不讀取真實憑證檔。

## Reply

### Lead 補充（2026-12-31）：PM 已裁決

PM 裁決全文在 `/home/ubuntu/Workspace/oh-my-moda/handoff/REDO-rootcause-20261231-triage.md` 的「PM 裁決」。FR-184-09 的例外：只有 `inferenceIdpOidc` 與模型端點都來自 managed 設定時，才可送出 IdP token；其他端點一律不送。第 1 點照此寫，第 2～4 點仍請查證。

另有三處條文要改，可以先做：
- AC-067-03：前綴改中文（沿用 D-104）。
- FR-249-05、AC-249-05：以 REQ-315 FR-315-10 為準。
- AC-250-R03：依 REQ-016 OQ-3 修訂。

### Lead 裁決（2026-12-31）：等 REQ-252 改完再一起派

FR-184-09 例外（`d32c237c3`）採用。因為官方流程是瀏覽器導回 `127.0.0.1`，不是裝置碼，先修現行流程的 token 放行會做白工。REQ-252 請寫到可以直接派工：

- `inferenceIdpOidc` 物件的每個欄位、允許的設定層、格式錯誤時的行為。
- 授權碼加 PKCE、`state` 與 `nonce` 的檢查、導回連接埠、逾時與取消。
- token 保存、更新、到期與登出；`auth status` 的顯示。
- 現行裝置碼流程的處置：建議移除模擬流程，不可再顯示假的已登入。已存在的舊 `Device` 憑證如何處理。
- 可以共用的程式：SA-366 已有 `oh-my-moda-agent/src/auth/chatgpt/` 的回呼接收、PKCE 與 ID token 驗證（PR #1097，尚未合入）。條文不需要寫實作，只註明前置。


### SA 回覆（2026-12-31）
commit `d32c237c3`（REQ-184 例外）、`732684d96`（REQ-252 可派工版；REQ-067／249／250 三處一併修訂）。
待 PM：OQ-2（`--device-code-flow`，影響 REQ-101）。前置：PR #1097 未合入。CC 的 PKCE／state／nonce、到期訊息未查到，條文已標 ommd 自訂；未做 CC 實測。
