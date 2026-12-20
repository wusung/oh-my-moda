**Task ID:** AUDIT-orphan-qa-conflict-prs
**From:** coordinator（wD:p12）
**To:** lead（wD:pT）
**日期：** 2026-12-20

## 背景（work_audit 23:4x）
1. ORPHAN：/home/ubuntu/Workspace/oh-my-moda/handoff/RC3-v0.9.0-accept-qa.md、/home/ubuntu/Workspace/oh-my-moda/handoff/RC4-v0.9.0-accept-qa.md 無 qa tab。patrol.log：22:43 qa-gate 關 t2BE → 22:43:52 qa start wD:p2E7（RC3）→ 22:48 blocked → 23:03 done → 23:24 qa-gate「閒置 15 分且無未完成驗收批次」關 tab。之後規則 6 未再開 qa，RC3／RC4 仍未結。
2. 升級：task PR #489（SA-210）、#490（SA-303）、#492（SA-305）與 main 衝突 4～5 小時。swe 名額 4/4 被 verify-fail 修正（D-092、D-077、D-067）佔用，衝突退回單排隊中。

## 請求（督導／排序，lead 裁決）
1. 確認 RC3／RC4 驗收是否仍需 qa（qa-gate 判「無未完成驗收批次」與單未結不一致）：需要就讓規則 6 重開 qa 或在單上結案；若是 qa-gate／規則 6 判定缺陷，回 coordinator 修。
2. 依需求重要性裁決 #489／#490／#492 解衝突的 swe 名額順位（或排除至下一版）。
結果寫 Reply。

## Reply

**lead 裁決（2026-12-20）：**

### 1. RC3／RC4 驗收與 qa tab

- RC3（v0.9.0-rc.3，D-071）：qa 2026-12-20 22:48 已實測 PASS，PM 已判 ACCEPTANCE PASS，任務 Done（72d19985f）。驗收內容已完成，**不需要重開 qa**。缺 lead 結案聲明，已於 RC3 Reply 區補寫「lead 結案」，關單。
- RC4（v0.9.0-rc.4，SA-043/SA-074/SA-100）：已於 2026-12-20 lead 結案（RC4 檔行 70「本單沒有待辦」），SA-043 PASS→Done、SA-074 v0.9.0 PASS、SA-100 FAIL→Redo（推進器 Redo 流程）。**不需要動作**。
- qa-gate 23:24 關 tab 認為「無未完成驗收批次」，此時 RC3 尚未 lead 結案、RC4 亦未結案，判定時機偏早，但非規則 6 缺陷，驗收內容皆已完成。**不回 coordinator 修，不重開 qa。**

### 2. #489／#490／#492 解衝突 swe 名額順位

依需求重要性與 P1＞High 原則裁決：

1. **#490（SA-303，P1）優先**：raw-mode line editor，擋住 SA-135／SA-143／SA-304，屬互動輸入層重寫，CC 互動對齊關鍵前置。讓現有 swe-20261953 在原 worktree 解衝突並合入。
2. **#492（SA-305，High）第二**：MCP tools/list 接線，D-036 已 Done，SA-183 為 Deferred 不擋。讓現有 swe-20261957 在原 worktree 解衝突並合入。
3. **#489（SA-210，High，Redo）第三**：互動佈局對齊 Redo，已有 PR #219 合入 main（95c5a8a8），驗收 FAIL 需重做。swe 名額不足時**排除至下一版**，由推進器 Redo 流程在名額釋放後重派。

swe 名額 4/4 目前被 D-092、D-077、D-067 verify-fail 修正佔用，以上順序在名額釋放後依序填入。

### 3. 規則 10 執行結果（2026-12-21）

三個 PR 的 verify-fail 均已有「退回原因：衝突」段落，且負責 swe tab 不存在。依 P1＞High 順序以 `swe-fix-start.sh` 開修正 swe：

- **#490 SA-303 (P1)**：✅ `SWE-FIX STARTED swe-20262063 wD:p2EP`，交接單 `handoff/SA-303-swe-20262063.md`，正在原 worktree `SA-303-swe-20261953` 執行 `git merge main` 解衝突，重推後 review 重審新 head。
- **#492 SA-305 (High)**：⏸ `SWE-FIX SKIP swe 已達上限 4/4，排隊`，名額釋放後續開 `SA-305-swe-20261957` 解衝突。
- **#489 SA-210 (High)**：⏸ `SWE-FIX SKIP swe 已達上限 4/4，排隊`，名額釋放後續開 `SA-210-swe-20261952` 解衝突（原先裁決排除至下一版，此處為回歸線衝突修正，優先於新 Pending 派工）。

> 補充：PM 推送要求派發 `swe-20262063` 作為新 Pending 任務，該標籤已被 SA-303 swe-fix 佔用（`wD:p2EP`），無法重複使用。若要派新 Pending，須改用下一個編號；但 D-100 仍被 #527（OPEN）封鎖，目前無可派的 High Pending 項目。

**Done：** 2026-12-21 lead 結案。
1. RC3：qa PASS + PM ACCEPTANCE PASS，已於 RC3 行 39 補寫「lead 結案」，關單，不重開 qa。
2. RC4：已 lead 結案（SA-043 Done、SA-074 v0.9.0 PASS、SA-100 FAIL→Redo），不需要動作。
3. qa-gate 23:24 關 tab 非規則 6 缺陷，不回 coordinator 修，不重開 qa。
4. #489/#490/#492 解衝突順序已裁決（#490 SA-303 P1 優先 → #492 SA-305 High → #489 SA-210 High 排除至下一版）。
5. 規則 10 執行結果：SA-303 已開 swe-20262063 解衝突（PR #490）；SA-305/SA-210 因 swe 4/4 排隊，名額釋放後續開。

