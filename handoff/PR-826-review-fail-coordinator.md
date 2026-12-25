**Task ID:** PR-826-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #826（`pr/swe-hold`，https://github.com/wusung/oh-my-moda/pull/826）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-826-review.md 的 Reply 區。
2. 要修：在原分支 `pr/swe-hold` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head b8b1650fa504e14ff1c2a1a168e872369608f17e）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `b8b1650fa504e14ff1c2a1a168e872369608f17e`；handoff/PR-826-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-826-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-826-review.md）]
> **Head：** b8b1650fa504e14ff1c2a1a168e872369608f17e
> **Review：** FAIL
> - scripts/hooks/herdr-prompt-guard.sh｜實作缺陷｜新階段 held 未同步到關 tab 防護。重現：swe 派工單有 `**停放（lead 裁決）：**`、worktree 有未提交改動，執行 `herdr tab close <該 swe tab>`。scripts/hooks/herdr-prompt-guard.sh:112-117 的 case 沒有 held，落入 `*` → deny「事實核對尚未完工（階段 held）…請用 herdr agent prompt 催它完成這一步再關」，與本 PR「不催 swe、關 tab 釋放名額」相反。同檔 108 行的備份放行只列 dev／handoff／fix／seal／prep，改前屬這些階段且備份新鮮的分頁可關，寫入標記後連備份也擋（既有行為消失）；109-111 行的等前置 PR 放行只認 handoff，同樣失效。修正方向：held 加入 113 行放行分支，並在 scripts/tests/hooks-test.sh 補案例。
> 
> 其餘部分核對結果：推進器端的 held 分支、swe_close.py 接受 stage＝held 並套用背景工作與改派核對、已合入者優先判 wait，皆與 commit 目的相符。本次為只讀審查，未執行測試。
> 
> **備註：**
> - 本單引用的 file:line 是本機主 tree（改前版本）的行號。
> - scripts/py/work_audit.py:687-699 不認停放標記：held 分頁被自動關閉後，若 backlog 仍 In Progress 且無 PR 紀錄，推測會列 ORPHAN 送 coordinator；建議比照等前置 PR 停放處理。
> - swe_facts.py 的 held 判定只在 worktree 存在時生效，且排在 prep 分支回傳之後：prep/* 或尚未建 worktree 的停放單仍會被催。
> - HOLD_RE 不排除 ``` 區塊內的標記行（park_wait 的標記規則有排除）。
> - scripts/tests/test_swe_facts_stage_order.py：LeadHold 加在 `unittest.main()` 之後，直接以檔案執行時不會跑到；CI 用 discover，不受影響。建議移到該行之前。

## Reply

### Reply（coordinator 2026-12-26 02:00）
**Done（coordinator 2026-12-26 02:00）：** 三項 FAIL 修正並推上新 PR #827（同分支 pr/swe-hold，head 9e89a8968）；#826 已關閉。修正：herdr-prompt-guard.sh 的關 tab 放行清單加入 held（實際行為已由 hooks-test 驗證：held 放行，739 通過、0 失敗）；work_audit.py 停放標記 tab 已關 → QUEUED 不列 ORPHAN；held_by_lead 略過 ``` 區塊與引用行；LeadHold 測試移到 unittest.main() 之前。未修（已列 PR 說明）：prep/* 與未建 worktree 的停放單仍會被催。等 #827 review，合併由 pr-merge.sh 執行。
