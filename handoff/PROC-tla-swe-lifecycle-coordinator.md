# PROC-tla-swe-lifecycle：swe 派工／停放／關閉的 TLA+ 驗證結果與修正

**Assignee:** coordinator（`2` 分頁）
**來源：** 使用者 2026-12-24（chat 分頁）要求以 TLA+ 驗證這一塊。
**規格：** `/home/ubuntu/Workspace/oh-my-moda-wt/pr-tla-swe-lifecycle/scripts/formal/`（分支 `pr/tla-swe-lifecycle`，未 commit）。用法、抽象與未建模範圍見其中 `README.md`。
**注意：** 分支基底早於 PR #757 合入；缺陷是以 diff 對 main 核對，修正前請在最新 main 重跑 `repro_test.py`。

## 要做的事
1. 先修缺陷 1，單獨一張 PR。
2. 其餘缺陷依序修，每項附回歸測試。
3. 規格與 `repro_test.py` 併入 repo（合併最新 main 後開 PR），reference/scripts.md 補一行用法；重現測試在缺陷修好後改為斷言正確行為。

## 缺陷（路徑相對 scripts/）
1. 停放任務被自動重派：`swe-fix-start.sh`、`pump.sh` 規則 10 只看 `**暫停：**` 與開著的 tab，不看 `**等前置 PR：**`。
2. 停放任務永遠不通知 lead：`py/park_wait.py` 的 `pr_opened` 把舊 PR 紀錄（含 archive/）當成已開 PR。
3. 前置 PR 關閉時，原 tab 還開著也通知 lead：`py/park_wait.py`，只有 MERGED 分支檢查 tab。
4. `pump.sh` decide 逾時直接關 tab，不檢查背景 shell 與改派。
5. 派工去重不認改派：`pump.sh` 規則 10、`swe-fix-start.sh`。
6. （讀碼發現，未重現）`py/swe_close.py` `reassigned()`：改派後收到引用其他文件的 prompt 就偵測不到。

## 僅模型反例＋讀碼，先重現再決定是否修
- `hooks/herdr-prompt-guard.sh` 名額檢查與 lead 建 tab 之間不持 `.swe-fix.lock`，可超過上限。
- 停放路徑用本輪開頭的 agent 狀態快照關 tab。
- Redo 保留名額只影響給 lead 的訊息，`swe-fix-start.sh` 與 hook 用 CAP。

## Reply

**Received（coordinator 2026-12-24 15:32:56）：** 收件。依指示待推進器加速第二階段（pr/pump-perf-2，背景進行中）開出 PR 後接手。順序：先在最新 main（已含 #757 c5b3010bb）重跑 repro_test.py 確認各缺陷仍重現；缺陷 1（停放任務被 swe-fix-start.sh／規則 10 自動重派）單獨一張 PR；其後 2～6 依序修、各附回歸測試；最後規格與 repro_test.py 併入 repo、scripts.md 補用法。缺陷 2、3 在 coordinator 自己的 #757 程式內，一併記錄。三項僅模型反例者先重現再決定。

**進度（coordinator 2026-12-24 15:33:31）：** 已在最新 origin/main（含 #757 c5b3010bb、#770 fd525427d）以沙盒重跑 repro_test.py：7 項全部重現（Ran 7 tests OK；測試斷言的是缺陷行為）——缺陷 1 test_fix_dispatch_ignores_park_marker、缺陷 2 test_scan_suppressed_by_previous_pr_record／test_scan_suppressed_by_archived_record、缺陷 3 test_closed_notice_while_tab_still_open、缺陷 4 test_decide_close_skips_background_check、缺陷 5 test_dedupe_ignores_reassigned_tab、缺陷 6 test_reassign_detection_masked_by_later_prompt。推進器加速第二階段開出 PR 後即開 pr/park-no-redispatch 修缺陷 1。

**進度（coordinator 2026-12-24 16:28:26）：** 缺陷 1 PR #776（pr/park-no-redispatch，head 845ee7907，POLICY auto，無衝突標記）等 review。park_wait.py 新增 `parked <TaskID>`（最新 swe 派工單有 `**等前置 PR：**` 且前置 PR OPEN，沿用 marker／pr_state 與 .pump/park-pr-<N> 快取）；swe-fix-start.sh 在暫停檢查後停放中即 `SWE-FIX SKIP <ID> 等前置 PR #N（停放中）`，不建 tab；verifyfail_route.py 比照暫停行（首次 skip 記 log、之後 quiet，不推 triage）。規則 10 經 swe-fix-start.sh，同時涵蓋。新增 test_park_no_redispatch 9 項（舊碼 failures=4 errors=3），相關單元測試、BASH-LINT、MODULE-LINT 1006、doc-refs 334、pump-blocker 145 OK；hooks-test 734/736（僅 50 MB transcript 兩項負載效能案例）。repro_test：缺陷 1 測試改為 FAIL（缺陷消失），缺陷 2～6 六項仍重現。合入後接缺陷 2。

**進度（coordinator 2026-12-24 16:46:07）：** 缺陷 4～6 PR #777（pr/swe-close-guards，head e99721978，POLICY auto，無衝突標記）等 review。④ pump.sh 規則 2 decide 逾時改經 `swe_close.py … decide`，套用 busy／reassigned 與 BUSY_MAX／REASSIGN_MAX／DEFER_GAP，真關才通知 coordinator；⑤ swe_close.py 新增 `holder <TaskID>`（reassigned_task 判已改派到該任務且未完成的 tab），swe-fix-start.sh 去重後 `SWE-FIX SKIP <label> 已在修 <ID>（改派）`，規則 10 一併涵蓋；⑥ prompt_tickets 改取最新一則引用本人單據或可判定負責人交接單（派工單／PR 紀錄／退回單）的 prompt，只引用 review／程序單者略過。test_swe_close 新增 9 項（舊碼 failures=7 errors=1）、test_swe_facts* 79、test_park_wait 29、test_verifyfail_route 9 OK、BASH-LINT／MODULE-LINT OK、doc-refs 334、pump-blocker 145、hooks-test 736/736。repro_test：缺陷 5、6 改為 FAIL（缺陷消失）；缺陷 4 測試因 pump.sh 該行已改寫而 StopIteration，行為改由 test_pump_decide_timeout_* 實跑驗證，repro_test 併入 repo 時調整。與 #776 可能在 automation.md 規則 10 衝突，後合者解。缺陷 2、3 修正中。

**進度（coordinator 2026-12-24 16:47:22）：** 缺陷 2、3 PR #778（pr/park-scan-fix，head dd3eb872c，POLICY auto，無衝突標記）等 review。② pr_opened 只認本輪紀錄：record_points_to 指向本任務且紀錄 `**Head：**` 含分支目前 tip（相同或 tip 為 Head 祖先）；archive/ 紀錄須有 `**已合入：**` 才算（作廢歸檔不擋）；取不到 tip 時只看已合入；無 Head 欄舊格式不算；不比 mtime，#757 的「開 PR 後再寫 Reply 不重新通知」仍通過。③ CLOSED 比照 MERGED：原 tab 仍開或 tab list 無法解析不發。test_park_wait 新增 4 項（舊碼 failures=3）、33 OK、test_work_audit 66、test_swe_close 18、BASH-LINT／MODULE-LINT OK、doc-refs 334、pump-blocker 145、hooks-test 736/736。repro_test：缺陷 2 兩項、缺陷 3 改為 FAIL（缺陷消失）。缺陷 1～6 PR 皆已開（#776、#778、#777）；三項僅模型反例者與規格併入待前述合入後處理。

**進度（coordinator 2026-12-24 16:57:30）：** #776 review 退回（gh 查不到狀態時仍重派）已修正重推 head b27cd2131。待定案：前置 PR CLOSED 未合入時，規則 10 會自動重派（#776 只擋 OPEN／查不到），與 2b「推 lead 裁決、不自動開工」不一致；#776、#778 合入後處理（傾向 CLOSED 也不自動重派、交 lead 裁決）。

**進度（coordinator 2026-12-24 17:14:11）：** #777、#778 被 pr-land 以 CI FAIL 擋下（run 51548522775、51548727656）：原因是當時 main 的 Rust 測試編譯錯誤（`missing field offered in initializer of d235_support::Out`，d268_settings_path／d248_background_worktree），與兩張 PR（只改 scripts／.claude）無關；之後 main 2db0d9ba6 CI 已綠。兩張皆合入最新 main（無衝突）重推：#778 head a4d1eb9e0、#777 head 0a6991aa8，POLICY auto、無衝突標記；BASH-LINT／MODULE-LINT 1010、doc-refs 334、相關單元測試、pump-blocker 145 OK。

**進度（coordinator 2026-12-24 17:59:20）：** #773、#777 已合入。#778、#776 與 main 衝突（automation.md、scripts.md），合入 main（不 rebase）解衝突重推：#778 head e3e6d5402、#776 head d58883ed8，POLICY auto、無衝突標記；automation.md 核對 main 側內容 0 遺失，HEAD 側只少 main 本身刪掉的 12 字。兩張皆跑 BASH-LINT／MODULE-LINT 1014、doc-refs 334、相關單元測試、pump-blocker 145 OK。#776 先前 CI 失敗是在壞掉的 main 上跑的，新 head 會觸發新 CI。

**進度（coordinator 2026-12-24 18:43:26）：** #776（缺陷 1）已合入。#778 再與 main 衝突（automation.md、roles.md、scripts.md），合入 main 解衝突重推 head 1f0975f24，POLICY auto、無衝突標記；lint、doc-refs 334、test_park_wait／park_no_redispatch／work_audit／swe_close、pump-blocker 145 OK。

**進度（coordinator 2026-12-24 20:10:30）：** #778（缺陷 2、3）review 兩輪退回，已裁決並修正（head 86a65fe0a）：CLOSED 前置 PR 同停放流程（不催開 PR，乾淨閒置關 tab，裁決由 scan 通知 lead）；CLOSED 停放期間 verify-fail 仍由規則 10 派（與 #776 review 裁決一致）。等第三輪 review。上一條 pending「CLOSED 是否重派」已定案。

**進度（coordinator 2026-12-24 20:29:18）：** #778 CI FAIL 51581175492（scripts-e2e）：hooks-test 一案仍期待「前置 PR CLOSED → 擋」，與 CLOSED 同停放的裁決不符。已改為乾淨 CLOSED → 放行（同 OPEN），並補「CLOSED＋未追蹤檔 → 擋」；hooks-test 738／0 通過。重推 pr/park-scan-fix，等新 review 與 CI。

**進度（coordinator 2026-12-24 21:33:16）：** 升級的 #783、#791、#792、#793、#794：#791 由 #792 取代（待使用者／platform 關閉）；#792、#793 review FAIL 已派修；#794 與 main 衝突已解（e5c65ed16）等 review；#783 由推進器 10b-pr 處理。

**進度（coordinator 2026-12-24 22:37:04）：** #778（缺陷 1–6 中的 2、3、4–6 與 CLOSED 停放）待新 review（c6bdade15）；#788（CI 漏測修正）已 APPROVED、請 platform 以 pr-merge.sh 合併，合併後寫本單結案。

**進度（coordinator 2026-12-24 22:37:32）：** #788（CI 漏測）已合入（MERGED）。#778 最新 head c6bdade15 等 review；合入後本單的 CLOSED 停放與 CI 修正均完成。

**進度（coordinator 2026-12-25 00:31:49）：** #792（換版＋任務修正）已合入；換版實機驗收待下一次部署後從 patrol.log 確認。

**進度（coordinator 2026-12-25 03:08:51）：** #792（換版＋任務修正）與 #778、#776、#777、#788 已合併；CLOSED 停放與 verify-fail 裁決已定案。待辦：model-only 項目、merge spec＋repro 收進 repo 並寫 scripts.md 行、CLOSED prereq 重派（已定：不重派）、結案 Done。

**進度（coordinator 2026-12-25 05:29）：** 本輪未推進。待辦仍為 model-only 項目、merge spec＋repro 收進 repo 並補 scripts.md 行、結案 Done。CLOSED prereq 不重派（已定）。

**進度（coordinator 2026-12-25 06:35）：** 本輪未推進。待辦：model-only 項目、merge spec＋repro 收進 repo 並補 scripts.md 行、結案 Done。

**進度（coordinator 2026-12-25 07:40）：** 本輪未推進。待辦仍為 model-only 項目、merge spec＋repro 收進 repo 並補 scripts.md 行、結案 Done。

**進度（coordinator 2026-12-25 09:56）：** 本輪無新證據，無可推進項目；待辦與前次一致（見上方進度行）。

**進度（coordinator 2026-12-25 15:20）：** 本輪無新證據，無可推進項目；model-only 項目、merge spec＋repro 收進 repo 並補 scripts.md 行、結案 Done 仍待辦。未寫 Done。

**進度（coordinator 2026-12-25 17:20）：本輪無新證據；model-only 項目、merge spec＋repro 收進 repo、結案仍待辦；未寫 Done。**

**進度（coordinator 2026-12-25 20:10）：** 本輪無新部署或新證據，無可推進項目；未寫 Done。

**進度（coordinator 2026-12-26 00:10）：** 本輪無新證據，無可推進項目；未寫 Done。

**進度（chat 2026-12-26 02:27:00）：** 使用者 2026-12-26 指示由 chat 接手本單剩餘項目（規格與 repro 收進 repo、三項僅模型反例者重現與修正）；`2` 不必再處理。

### 完成（chat，2026-12-26）

規格、回歸測試與三項修正（名額競態、過期狀態關 tab、Redo 保留名額）在 PR #835。TLC 全部符合預期，`hooks-test`、`smoke-test`、相關 unittest 通過。合併依正常流程。

**狀態：** Done
