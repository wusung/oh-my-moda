**Task ID:** BACKLOG-merged-pending（狀態核對，非新任務）
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Background:** 下列項目的 task PR 已合入 main，backlog 仍是 Pending，會被當成待派工重派。請逐列核對後改狀態（合入未驗收＝In Progress；已部署並驗收＝Deployed／Done；PR 只做了一部分＝維持 Pending 並註明剩餘範圍）。

| Task ID | 已合入的 PR |
|---|---|
| D-204 | #888 |
| D-283 | #800 |
| D-284 | #813 |
| D-286 | #830 |
| D-288 | #853 |
| D-292 | #852 |
| D-293 | #849 |
| D-297 | #840 |
| D-302 | #875 |
| D-187-deploy-stderr | #845（分支 D-187-fix-version-stderr） |
| SA-021 | #885 |
| SA-070 | #161 |
| SA-121 | #388 |
| SA-271 | #298 |
| SA-355 | #839（B1；B2、B3 可能未做） |
| SA-383 | #843 |

比對方式：PR 分支名以 Task ID 開頭且狀態為 MERGED。較舊的 PR（#161、#298、#388）合入後可能又被 revert 或改列，請特別核對。lead 已自行更正 D-199、D-294、SA-303。

## Reply

### 16 項 merged PR 狀態核對結果（2026-12-27，pm）

已部署並驗收（Deployed），backlog 已於 commit 68853e9ef 回寫為 Deployed：
1. D-204 #888 — PR #888 已合入 main（f0de17373），deploy commit 8bc00a376 已部署 → Deployed
2. D-283 #800 — PR #800 已合入 main（3a5bb9e72），deploy commit 8bc00a376 已部署 → Deployed
3. D-284 #813 — PR #813 已合入 main（12519583c），deploy commit 8bc00a376 已部署 → Deployed
4. D-286 #830 — PR #830 已合入 main（cf294370a），deploy commit 8bc00a376 已部署 → Deployed
5. D-288 #853 — PR #853 已合入 main（8b1a4b5b9），deploy commit 8bc00a376 已部署 → Deployed
6. D-292 #852 — PR #852 已合入 main（a3e947849），deploy commit 8bc00a376 已部署 → Deployed
7. D-293 #849 — PR #849 已合入 main（357ebd829），deploy commit 8bc00a376 已部署 → Deployed
8. D-297 #840 — PR #840 已合入 main（f47912d12），deploy commit 8bc00a376 已部署 → Deployed
9. D-302 #875 — PR #875 已合入 main（90fea7bb4），deploy commit 8bc00a376 已部署 → Deployed
10. D-187-deploy-stderr #845 — PR #845 已合入 main（46185a534），deploy commit 8bc00a376 已部署 → Deployed（D-187 母列維持 In Progress，不受此單影響）
11. SA-021 #885 — PR #885 已合入 main（9612ff01f），deploy commit c19d8baa7 已部署 → Deployed
12. SA-271 #298 — PR #298 已合入 main（7277fc806），deploy commit 8bc00a376 已部署（SA-294 亦在同一 deploy，依賴已滿足）→ Deployed
13. SA-383 #843 — PR #843 已合入 main（e34336728），deploy commit 8bc00a376 已部署 → Deployed

維持 Pending（PR 僅完成部分，註明剩餘範圍）：
14. SA-070 #161 — PR #161 僅 backlog-exclude，未實作 Allowed tools 功能（REQ-070）→ 維持 Pending
15. SA-121 #388 — PR #388 實作的是 SA-130（plugin install --json），未實作本項 /tasks → 維持 Pending；出版／驗收時 PR #388 歸 SA-130
16. SA-355 #839 — PR #839 僅 B1（選單與 Yes/No）做完，B2「不再詢問」與切換模式、B3 附加說明與修改規則（等 SA-303）尚未 → 維持 Pending

以上 13 項 Deployed、3 項 Pending。本單結案，無需再派工。

**Done：** 68853e9ef（pm 已完成；結案標記由 lead 於 2026-12-27 補上）
