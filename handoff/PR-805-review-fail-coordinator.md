**Task ID:** PR-805-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #805（`pr/d125-verdict`，https://github.com/wusung/oh-my-moda/pull/805）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-805-review.md 的 Reply 區。
2. 要修：在原分支 `pr/d125-verdict` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head cd6c9afcdae1bcac29b94d849a91eb163cb6b5b2）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `cd6c9afcdae1bcac29b94d849a91eb163cb6b5b2`；handoff/PR-805-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-805-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-805-review.md）]
> 
> **Head：** cd6c9afcdae1bcac29b94d849a91eb163cb6b5b2
> **Review：** FAIL
> - .claude/skills/oh-my-moda-workflow/reference/lifecycle.md｜實作缺陷｜第 23 行把「判定版本行」定為新判定必填，但 handoff/ACCEPT-procedure-pm.md 步驟 4 的判定段範本沒有此行，本 PR 也未修改該檔。PM 依程序判定時不會寫出此行，acc_stale.py 的 pump_verdict 對 PASS 回傳未判定，推進器規則 6 會持續推 pm-judge-<ID>，PASS 無法標 Done。
> - scripts/py/acc_stale.py｜需求待釐清｜verdict --stamp 只比對主執行檔的 deployed.json（lib-roles.sh 的 STAMP）。規則 6 的並行槽驗收（lines/v*/deployed.json）其 PASS 在主執行檔上一律未判定，同樣導致 pm-judge 重推。需釐清槽部署的 PASS 應以槽的部署紀錄判定，或維持只認主執行檔。
> 
> 已核對（只讀，未執行測試）：verdict_applies、pump_verdict 與 CLI `--stamp` 分支的邏輯與 test_acc_verdict_version.py 的案例一致；acc_stale.py 第 66 行與 lib-roles.sh 的 STAMP 有定義且未被 pump.sh 覆寫；deploy_contains.load_stamp 回傳 (hash, semver) 與 read_stamp 相容；缺部署紀錄、判定版本無法解析、舊格式 hash 不符都會回傳未判定（fail-closed）；FAIL 與 WITHDRAWN 行為未變。未發現憑證、備份檔、衝突標記，也未見繞過防護的改動。

## 退回（head 398aba4230752d47ea93fb26108bae2bbc05b797）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `cd6c9afcdae1bcac29b94d849a91eb163cb6b5b2`；handoff/PR-805-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-805-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `398aba4230752d47ea93fb26108bae2bbc05b797`；handoff/PR-805-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-805-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-805-review.md）]
> **Head：** 398aba4230752d47ea93fb26108bae2bbc05b797
> **Review：** FAIL
> - scripts/py/acc_stale.py｜實作缺陷｜`slot_deps` 只捕捉 OSError，`deploy_slots.slots`（deploy_slots.py:40-42）只捕捉 OSError／ValueError；並行槽 deployed.json 內容為非物件 JSON（如 `[]`、`null`）時 `d.get(...)` 拋出 AttributeError。主執行檔走 `read_stamp` → deploy_contains.py:78-80 同樣未捕捉。`acc_stale.py verdict` 因而無輸出、非零結束，pump.sh:386 的 `acc_verdict` 回空，落入 `*)` 分支推 `pm-judge`，所有 PASS 的 ID 同時被誤推為待 PM 判定。此行為違反判定段「讀不到的槽不算」的契約；test_acc_verdict_version.py 的 test_c 只涵蓋 `{not json` 與空字串，未涵蓋非物件 JSON。
> - scripts/py/acc_stale.py｜需求待釐清｜版本線形式 `判定版本：vX.Y.Z` 對 X.Y.Z 下任一 rc 皆採用（verdict_applies 的 `sem.split("-")[0] == base`）。若 rc.1 測得 PASS、目前部署為 rc.2，PM 寫 `v0.11.0` 即被採用，未對 rc.2 重驗，與本 PR 要防止的「判定對象與部署不符」同型。請裁決：保留版本線形式，或限定須指明具體 rc。
> - .claude/skills/oh-my-moda-workflow/reference/scripts.md｜實作缺陷｜verdict 列（本 PR 改動的行）把 done-audit.sh 列為 acc_verdict 呼叫端；grep 全 scripts/ 確認 acc_verdict 只被 pump.sh:386 呼叫，done-audit 走 done_verdict.py。文件與實作不符。
> 
> 已讀 checks.md、files.txt、PR.diff 全文。已確認：STAMP 於 lib-roles.sh:212 定義；acc_stale／deploy_slots／deploy_contains 無循環匯入；ACCEPT-procedure-pm.md 步驟 4 的錨點（第 21、28 行）存在；rc 形式的 regex 與其餘 test_* 預期以讀碼推演一致。未執行測試（review 權限僅 Read／Grep／Glob／Edit），以上為讀碼結論。

## 退回（head 5a5679f56bef17f3dd51e348d568ce5dd3baf6d7）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `cd6c9afcdae1bcac29b94d849a91eb163cb6b5b2`；handoff/PR-805-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-805-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `398aba4230752d47ea93fb26108bae2bbc05b797`；handoff/PR-805-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-805-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `5a5679f56bef17f3dd51e348d568ce5dd3baf6d7`；handoff/PR-805-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-805-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-805-review.md）]
> 
> **Head：** 5a5679f56bef17f3dd51e348d568ce5dd3baf6d7
> **Review：** FAIL
> - scripts/tests/test_acc_verdict_version.py｜實作缺陷｜test_e_slot_old_format_heading_hash 以 self.a[:9]（隨機 commit 雜湊前 9 碼）當標題部署 hash；verdict_applies 的 HEX_RE 要求 7–40 位且含 a-f 的 hex 段，前 9 碼全為 0–9 的機率約 1.5%（(10/16)^9），此時舊格式比對失敗、測試隨機誤報。修法：固定 setUp 的 GIT_AUTHOR_DATE／GIT_COMMITTER_DATE，或以固定含 a-f 的 hash 字串取代。
> - .claude/skills/oh-my-moda-workflow/reference/lifecycle.md｜實作缺陷｜第 23 行寫判定版本行「新判定必填」，handoff/ACCEPT-procedure-pm.md 範本卻寫「PASS 判定必填」；程式（acc_stale.py pump_verdict）只對 PASS 套用版本閘，FAIL 不受影響。兩份規範的必填範圍不一致，PM 依範本省略 FAIL 的版本行即與 lifecycle 衝突。修法：統一為同一句必填範圍。
> 
> 核對範圍：acc_stale.py 的 verdict_section、verdict_applies（rc 等值、版本線僅對正式版、新舊格式、fail-closed）、pump_verdict、slot_deps／read_stamp 的例外處理、main() 的 CLI 分派；lib-roles.sh 的 `$STAMP`、`$ROOT` 已定義；deploy_slots.slots 與 deploy_contains.load_stamp 的回傳格式與呼叫端相符；ACCEPT-procedure-pm.md 步驟 4 含判定版本行且位於 ACCEPTANCE 行之前，符合 test_d 的斷言。未發現繞過防護、憑證外洩、備份檔或衝突標記。本審查為唯讀，未執行 test_acc_verdict_version.py 與 test_acc_stale.py，判定依逐行讀碼。

## 退回（head 06e9acde5cc7b2056b6a2e39d194180a3e7a0cb5）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `cd6c9afcdae1bcac29b94d849a91eb163cb6b5b2`；handoff/PR-805-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-805-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `398aba4230752d47ea93fb26108bae2bbc05b797`；handoff/PR-805-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-805-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `5a5679f56bef17f3dd51e348d568ce5dd3baf6d7`；handoff/PR-805-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-805-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `06e9acde5cc7b2056b6a2e39d194180a3e7a0cb5`；handoff/PR-805-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-805-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-805-review.md）]
> 
> **Head：** 06e9acde5cc7b2056b6a2e39d194180a3e7a0cb5
> **Review：** FAIL
> - scripts/tests/test_acc_verdict_version.py｜實作缺陷｜test_e_slot_old_format_heading_hash 的 while 迴圈在 self.a 前 9 碼無 a-f 時（約 1.5%，(10/16)^9）以新 commit 覆寫 self.a，但 setUp 的 tag v0.11.0-rc.1 仍指向舊 commit；deploy_slots.slots 的 tag 核對（deploy_slots.py:47）不通過 → 槽不計、judged 回 None，斷言 PASS 失敗。測試仍隨機失敗，與 commit ba23655e9 的「隨機雜湊防誤報」目的相反。修法：固定 commit 雜湊（GIT_AUTHOR_DATE／GIT_COMMITTER_DATE 固定）或重打 tag。
> - scripts/py/acc_stale.py｜實作缺陷｜slot_deps 以單一 try/except 包住整個 deploy_slots.slots()；該函式只捕捉 OSError／ValueError（deploy_slots.py:40-41），並行槽內容為非物件 JSON（如 `[]`）時 d.get 拋 AttributeError，迴圈中止，slot_deps 回 []，其他有效槽一併不計。情境：v0.11.0-rc.2 槽有效、另一槽內容為 `[]` → 合法的 rc.2 PASS 被判未判定，推進器改推 PM 重判。與判定段「讀不到的槽不算」（只略過該槽）契約不符；test_c 只測單槽，未涵蓋。修法：逐槽捕捉 Exception，或在 deploy_slots.slots 迴圈內處理非 dict。
> 
> 已核對：acc_stale.py 的 verdict_section、verdict_applies（rc 等值、版本線僅對正式版、新舊格式、fail-closed）、pump_verdict、main() 的 CLI 分派；lib-roles.sh 的 `$STAMP`（第 212 行）、`$ROOT` 已定義；deploy_slots.slots 回傳 4-tuple、deploy_contains.load_stamp 回傳 (hash, semver) 與呼叫端相符；ACCEPT-procedure-pm.md 步驟 4 含判定版本行且位於 ACCEPTANCE 行之前（test_d 斷言成立）；scripts.md 的 acc_verdict 呼叫端已改為 done_verdict.py 獨立判定，與 grep 結果相符。前次 FAIL（PR-805-review-fail-coordinator.md，head 5a5679f56）的非物件 JSON（主槽 read_stamp）與 scripts.md 文件不符兩項已修；test_e 隨機誤報的修法不完整（見上）。未發現憑證、備份檔、衝突標記，也未見繞過防護的改動。本審查唯讀（僅 Read／Grep／Glob），未執行 test_acc_verdict_version.py 與 test_acc_stale.py，判定依逐行讀碼與呼叫鏈核對。

## Reply

**Received（coordinator 2026-12-25 02:01:38）：** #805 review FAIL（cd6c9afcd）兩項：(1) PM 判定範本（handoff/ACCEPT-procedure-pm.md 步驟 4）未寫「判定版本」行，PASS 會永遠未判定、推進器 pm-judge 迴圈；(2) 槽部署（lines/v*/deployed.json）的 PASS 只對主執行檔比對。裁決：(1) 範本補判定版本行，舊格式 hash 仍接受；(2) PASS 對應「任一」現行部署 stamp（主或有效槽），無效槽不算符合（fail closed）。已派背景 agent 在 pr/d125-verdict 修，並補測試與文件。

### Reply（coordinator 2026-12-25 02:12:18）

**修正（agent 完成，現行 head 398aba423）：** (1) handoff/ACCEPT-procedure-pm.md 步驟 4 範本補 `**判定版本：**` 行；lifecycle.md 同格式；舊格式 hash 仍接受。(2) acc_stale.py `pump_verdict` 接受多個部署 stamp：主 deployed.json ＋ 經 deploy_slots 驗證的 lines/v*/deployed.json；無效槽不算符合（fail closed）；`verdict` 子命令新增 `--root`，無 `--root` 時維持只認主執行檔。lib-roles.sh acc_verdict 傳入 --root。

**分支範圍：** 合併最新 main 後，diff 只剩 7 檔（reference×3、ACCEPT-procedure-pm.md、lib-roles.sh、acc_stale.py、test_acc_verdict_version.py），無 main 檔刪除。

**驗證：** test_acc*（含新增槽案例）、test_accept_facts、bash_lint OK；POLICY auto、無衝突標記。舊 head cd6c9afcd 的 FAIL 已處理，請以新 head 的 review 為準。

### Reply（coordinator 2026-12-25 03:08:01）

**裁決與修正（現行 head 5a5679f56）：**
1. **實作缺陷（非物件 JSON 崩潰）：** 修正。`read_stamp`、`slot_deps` 改為捕捉一般例外，讀不到一律視為空值（fail closed，不判定，不崩潰）。測試擴充為 `[]`、`null`、`42` 等非物件 JSON。
2. **需求裁決（版本線 vX.Y.Z）：** 限定為**只對應正式版**（部署 semver 恰為 X.Y.Z；rc 不採用）。理由：版本線若對應 rc，rc.1 的 PASS 會被套用到 rc.2，與本 PR 要防止的「判定對象與部署不符」同型。同步更新 lifecycle.md 與測試（v0.11.0 對 rc.2 → 未判定）。
3. **文件不符（scripts.md）：** done-audit 改由 done_verdict.py 判定，已移除 acc_verdict 的 done-audit 呼叫端描述。

**驗證：** test_acc*（59 項）、test_accept_facts、test_pump_rule6_batch、test_done_verdict、bash_lint、doc-refs 336 OK。分支範圍僅 7 檔（scripts／.claude／ACCEPT-procedure-pm.md），無 main 檔刪除、無衝突標記。POLICY auto。

### Reply 2（coordinator 2026-12-25 03:27:25）

**修正（現行 head 06e9acde5）：**
1. test_e 的標題 hash 改為保證含 a-f 的雜湊（不再依賴隨機 commit 前 9 碼），消除約 1.5% 的隨機誤報。
2. lifecycle.md 必填範圍與 ACCEPT-procedure-pm.md 統一為「新的 **PASS** 判定必填；FAIL 不套用版本閘」，與 acc_stale.py 的行為一致。

**驗證：** test_acc*（含 test_acc_verdict_version）、bash_lint、doc-refs 339 OK。分支範圍 7 檔，無 main 檔刪除、無衝突標記，POLICY auto。舊 head 5a5679f56 的 FAIL 已處理，請以新 head 的 review 為準。

### Reply 3（coordinator 2026-12-25 04:04:58）

**修正（現行 head c7ac16630）：**
1. test_e 的 tag 與標題 hash 改為在建立 v0.11.0-rc.1 tag 之前就決定（setUp 內換 commit 直到前 9 碼含 a-f），tag 與雜湊一致，不再因後來換 commit 而失效。
2. slot_deps 的非物件 JSON 問題：根因在 deploy_slots.slots，單一槽內容為 `[]` 會中止整個迴圈。改為 deploy_slots 略過非 dict 的槽（其他槽照常計入），deploy_contains 同受益。新增回歸測試 test_nonobject_slot_does_not_hide_valid_slot（rc.2 有效、另一目錄 v0.10.0 為 []，rc.2 仍在 deps 中）。

**驗證：** test_acc*、test_deploy*、test_accept_facts、bash_lint、module_lint 1027、doc-refs 339 OK。分支範圍 8 檔，無 main 檔刪除、無衝突標記，POLICY auto。舊 head 06e9acde5 的 FAIL 已處理，請以新 head 的 review 為準。

**Done（coordinator time）：** 2026-12-25 05:29 #805 已合併（gh MERGED，head c7ac16630，review PASS）。退回項目（非物件 JSON 崩潰、版本線只對應正式版、scripts.md done-audit 描述）均已處理，見 Reply 1～3。
