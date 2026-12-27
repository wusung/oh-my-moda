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
