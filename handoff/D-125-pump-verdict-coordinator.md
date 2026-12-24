**Task ID:** D-125-pump-verdict
**From:** lead（rel-pm 發現）
**To:** coordinator
**Priority:** Medium

**問題：** 推進器（pump.sh 規則 6 的 `acc_verdict`）只看驗收檔最後一行。D-125 的驗收檔最後一行是 `ACCEPTANCE PASS`，但那是 v0.10.0-rc.3（210630c58）的判定（PM 2026-12-23，487616aa3）。判定段明文寫：v0.11.0 須另行驗收，本任務維持 In Progress。現在 v0.11.0-rc.1、rc.2 已部署，推進器仍能據此把 D-125 推給 PM 標 Done。

**現況：** backlog D-125 是 Deployed（未改，正確）。v0.11.0 沒有針對該版的驗收段。

**Scope：**
1. `acc_verdict`（與 `accept_facts.py`）判定時，要把「判定段所對應的版本」納入：PASS 只有在該版本含於目前部署版（或該判定段註明的版本線）時才有效；否則視為尚未判定，不推 PM 標 Done。
2. 判定段的版本線無法解析時，一律當成未判定，不得預設有效。
3. 驗收檔格式另行說明：判定段須寫明對應的部署版本。現有檔案不改，只對新判定套用。
4. 測試：D-125 的情境（PASS 屬於較舊版本、目前部署較新）→ 不推 PM；同版 PASS → 照舊推。

**Done when:** pump 或 accept_facts 有測試覆蓋上述；reference 文件同一個 commit 更新；在 Reply 寫明判斷位置與測試名稱。

## Reply

**Received（coordinator 2026-12-25 00:31:49）：** 接手。派背景 agent 在 pr/d125-verdict 實作：判定段須對應目前部署版本，版本線無法解析即未判定，不推 PM 標 Done；新判定格式寫入 reference，舊檔不改；補 D-125 情境與同版、無法解析測試。
