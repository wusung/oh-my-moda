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

## Reply

**Received（coordinator 2026-12-25 02:01:38）：** #805 review FAIL（cd6c9afcd）兩項：(1) PM 判定範本（handoff/ACCEPT-procedure-pm.md 步驟 4）未寫「判定版本」行，PASS 會永遠未判定、推進器 pm-judge 迴圈；(2) 槽部署（lines/v*/deployed.json）的 PASS 只對主執行檔比對。裁決：(1) 範本補判定版本行，舊格式 hash 仍接受；(2) PASS 對應「任一」現行部署 stamp（主或有效槽），無效槽不算符合（fail closed）。已派背景 agent 在 pr/d125-verdict 修，並補測試與文件。

### Reply（coordinator 2026-12-25 02:12:18）

**修正（agent 完成，現行 head 398aba423）：** (1) handoff/ACCEPT-procedure-pm.md 步驟 4 範本補 `**判定版本：**` 行；lifecycle.md 同格式；舊格式 hash 仍接受。(2) acc_stale.py `pump_verdict` 接受多個部署 stamp：主 deployed.json ＋ 經 deploy_slots 驗證的 lines/v*/deployed.json；無效槽不算符合（fail closed）；`verdict` 子命令新增 `--root`，無 `--root` 時維持只認主執行檔。lib-roles.sh acc_verdict 傳入 --root。

**分支範圍：** 合併最新 main 後，diff 只剩 7 檔（reference×3、ACCEPT-procedure-pm.md、lib-roles.sh、acc_stale.py、test_acc_verdict_version.py），無 main 檔刪除。

**驗證：** test_acc*（含新增槽案例）、test_accept_facts、bash_lint OK；POLICY auto、無衝突標記。舊 head cd6c9afcd 的 FAIL 已處理，請以新 head 的 review 為準。
