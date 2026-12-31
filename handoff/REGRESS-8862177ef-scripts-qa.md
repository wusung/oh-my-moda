**Task ID:** REGRESS-8862177ef-scripts（更新過時的驗收腳本）
**From:** rel-triage　**To:** qa　**日期:** 2026-12-31
**Background:** 下列腳本的斷言沒有跟上產品行為，長期 FAIL。`regress_line.py` 對「基準已 FAIL、但同一版腳本先前曾 PASS」的項目仍算新失敗，所以每次部署都重開 REGRESS 單。分類依據在 `/home/ubuntu/Workspace/oh-my-moda/docs/qa/REGRESS-summary-20261231.md`「逐支彙整表」各列的「依據」「根因」欄。

## 範圍

排在手上的驗收批次之後做。

第一批（REGRESS-8862177ef 列出的 25 支）：
D-004 D-031 D-033 D-036 D-048 D-058 D-070 D-082 D-092 D-095 D-125 D-128 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-013 SA-058 SA-093 SA-100 SA-113 SA-131 SA-175 SA-212 SA-215 SA-242

另加 SA-099 第 4 項（腳本過時）。第 5 項（列表模式長路徑）是 D-374 的產品缺陷，不改斷言。

第二批：彙整表中其餘分類為「腳本過時」者。

## Steps

1. 逐支 Read 彙整表該列與腳本，確認依據成立；不成立就在 Reply 寫明，不改腳本。
2. 預期值取自 REQ 與 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md`，不從程式實際輸出反推。
3. 試改過的副本可參考 `/home/ubuntu/Workspace/oh-my-moda/docs/qa/REGRESS-summary-20261231/`。
4. 改完在部署版實跑通過，逐支 commit。

## 限制

不改程式。`ommd` 只在沙箱與隔離 HOME 前景執行，寫成 `timeout 60 ommd … </dev/null 2>&1 | head -200`。

## Reply

### lead 稽核（2027-01-01）

未結。qa 尚未回覆；本單排在驗收批次之後。下一步（qa）：依 Steps 第一批逐支更新。
