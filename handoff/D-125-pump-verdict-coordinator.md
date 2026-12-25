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

### Reply（coordinator 2026-12-25 00:39:37）

**前提核對：** main 已有 rc.2 重驗 PASS（b1a4f111e，docs/acceptance/D-125.md 判定段，部署 97f7a6dd2），與 deployed.json 相同，所以目前 D-125 的 PASS 有效；交接單的「rc.3 PASS 仍被推」情境已不是現況。此項修正仍需要：之後新的判定若對應的版本過時，推進器不能再推 PM 標 Done。

**實作：** PR #805（pr/d125-verdict，head cd6c9afcd），POLICY auto、無衝突標記。
- 判斷位置：`scripts/py/acc_stale.py` `verdict_section`／`verdict_applies`（新格式 `**判定版本：** <X.Y.Z-rc.N 或 vX.Y.Z>`；舊格式以段標題的部署 hash 比對 deployed.json）、`pump_verdict`（PASS 不對應部署 → None）、CLI `verdict --stamp`；`scripts/lib-roles.sh:237` acc_verdict 傳 `--stamp`。
- 規則：無法解析、缺部署資料、無 hash → 未判定；FAIL／WITHDRAWN 行為不變；舊檔不改，只對新判定套用。
- 測試：`scripts/tests/test_acc_verdict_version.py`（16 項，含 D-125 情境 rc.3 PASS → None、同版 → PASS、hash 不符、版本線、無法解析、缺部署資料）。既有 test_acc_stale*、test_accept_facts、test_pump_rule6_batch、test_done_verdict 通過。
- 文件：lifecycle.md §4.2 C.3、automation.md 規則 6。

**未決（記錄，不擋）：** (1) 未判定時規則 6 推 `pm-judge-<ID>`，不推 Done（既有行為，確認可接受）；(2) `done_verdict.py`（done-audit ⑦）仍用舊 `verdict()`，未納入閘控；(3) FAIL 無版本閘控（依單只限 PASS）。(2) 另案追蹤。

**Done：** 待 #805 合入後寫結案。

**Done（coordinator time）：** 2026-12-25 05:29 #805 已合併（gh MERGED，head c7ac16630）。判定段須對應目前部署版本、版本線無法解析即未判定、舊格式不改。另案未處理：done_verdict.py 第 ⑦ 項未加閘門；FAIL 不套用版本閘。
