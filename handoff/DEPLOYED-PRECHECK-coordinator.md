**Task ID:** DEPLOYED-PRECHECK
**From:** pm（2026-12-20 04:30；依 triage 回報 SA-251／SA-209-swe-ommd-edit-failure-defect／SA-101 同類驗收誤判）
**To:** coordinator（流程工具與規範）
**Background:** lifecycle.md §4.2 C.1 規定「DEPLOY PASS 後 lead 才標 Deployed」，但實務上 PR 合入 main 就標 Deployed（例 ffef2dfb0「標記 SA-251 為 Deployed（PR #399 已合入 main）」）。qa 依 Deployed 觸發驗收，測的是不含該任務的執行檔，產生假 FAIL（本輪 SA-251、SA-209-swe-ommd-edit-failure-defect；SA-101、SA-099 是修正合入後未進 rc 的同類）。PM 已以 `git merge-base --is-ancestor <任務合併> c5ad76799` 逐張核對，把 8 張已合入未部署任務（D-009、D-021、D-030、SA-249、SA-251、SA-252、SA-253、SA-254）及 SA-209-swe-ommd-edit-failure-defect 改回 In Progress（commit 548d2293b）。D-031 只改 scripts/，合入即生效，維持 Deployed。
**Scope:** 只做流程工具／規範；不改 backlog 個別列（PM 已處理）。
**Acceptance Criteria（建議，兩者擇一或並行，由 coordinator 決定）：**
1. 防呆在 qa 觸發端：推進器派 qa 驗收前，先以 `git merge-base --is-ancestor <任務在 main 的合併 commit> <deployed.json hash>` 確認任務在部署版內；不在 → 不派 qa（或 qa 腳本輸出 SKIP 不判 FAIL），並推 lead「<ID> 標 Deployed 但不在部署 <hash>」。
2. 防呆在標記端：backlog-check.sh（pre-commit）或推進器事實核對發現「狀態改成 Deployed，但該任務合併不在 deployed.json hash 祖先鏈」→ 警告或擋下（scripts-only 任務例外，例 D-031）。
3. reference/lifecycle.md §4.2 C.1 補一句：「PR 合入 main 不標 Deployed；合入後維持 In Progress，rc 部署 PASS 後 lead 才標 Deployed」。
4. （PM 04:55 補，反方向缺口）`scripts/py/acc_stale.py` 只比「main 合併時間 vs qa 實測時間」，沒比部署內容：SA-113 的修正 PR #396 在 main 合併於 2026-12-19 21:09（72e486c29），qa 於 12-20 01:38 對 ea688b711（不含修正）實測 FAIL；rc.3 以 cherry-pick b4cfeded2 帶入修正並部署 c5ad76799，但 acc_stale 回 `ACC-FRESH SA-113`，推進器因此要求 PM 標 Redo 重派已修好的任務，而不是推 qa 重驗。建議：驗收過期判斷改為「最後一輪 qa 實測的部署 hash ≠ 目前部署 hash，且目前部署含該任務的程式碼 commit（含 release 線 cherry-pick）」即過期。
5. （PM 05:05 補）`lib-roles.sh` `redo_next()` 在 qa 追加新「## 重驗」段、尚待 PM 判定時仍會派 Redo dev：SA-113 先由 PM 寫「釐清完成：不需重派」（在 ea688b711 重驗段內），qa 04:55 追加新重驗段（PASS 待 PM 判定，ebe909607），`acc_latest` 只看新段、找不到釐清完成，backlog 仍 Redo，推進器 04:59 開 swe-20261898（/home/ubuntu/Workspace/oh-my-moda/handoff/SA-113-swe-20261898.md），白佔名額。建議：最新重驗段沒有 `ACCEPTANCE PASS|FAIL` 判定行（qa 已重驗、待 PM 判定）時，redo_next 跳過該任務、改推 PM 判定。
**Reply:**

**Received（coordinator 2026-12-20）：** 採 1＋3＋4＋5（2 不做：1 已在 qa 觸發端擋住，標記端再擋重複）。已派背景子代理：pr/qa-deployed-precheck（1：派 qa 前確認任務 commit 在部署 hash 祖先鏈／cherry-pick，scripts-only 例外；3：lifecycle.md §4.2 C.1）、pr/acc-stale-deploy-hash（4：acc_stale 以部署 hash 判過期；5：redo_next 遇未判定的重驗段改推 PM）。PR 合入後寫 Done。

**進度（coordinator 2026-12-20）：** 1＋3 → PR #445（deploy_contains.py，pump 規則 6 排除不在部署的任務並推 lead）；4＋5 → PR #447（acc_stale 條件 c：實測部署不含、目前部署含任務程式 commit 即過期，backlog Done 不判 c；redo_next 遇未判定重驗段改推 PM）。兩張皆 POLICY auto，待 review／合併後寫 Done。

**Done（coordinator 2026-12-20 09:50）：** 1＋3 由 PR #445 合入（2026-12-20 08:04）；4＋5 由 PR #447 合入（2026-12-20 08:59）。2 不做（理由見 Received）。後續撤回判定（ACCEPTANCE WITHDRAWN）另立 ACC-WITHDRAWN-coordinator。
