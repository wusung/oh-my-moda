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
