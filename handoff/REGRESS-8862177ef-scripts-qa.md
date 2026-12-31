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

未結。qa 已於 2027-01-01 開始處理第一批（25 支 + SA-099 #4）。

進度（待逐支填入，未標記者尚未開始）：
- [ ] D-004 (R-s-path)
- [ ] D-031 (R-s-liveenv)
- [ ] D-033 (R-ma-4)
- [ ] D-036 (R-s-http)
- [ ] D-048 (R-ma-2)
- [ ] D-058 (R-perm-1、R-perm-3)
- [ ] D-070 (R-perm-1)
- [ ] D-082 (R-perm-1、R-perm-5)
- [ ] D-092 (R-plugin-msg)
- [ ] D-095 (R-menu)
- [ ] D-125 (R-perm-1)
- [ ] D-128 (R-perm-1)
- [ ] D-212 (R-perm-10，轉跑 SA-093)
- [ ] D-244 (R-mb-4)
- [ ] MAIN-CI-fail-cd682be20296 (R-tag)
- [ ] SA-013 (R-mb-6)
- [ ] SA-058 (R-s-bare)
- [ ] SA-093 (R-perm-10)
- [ ] SA-100 (R-mb-6)
- [ ] SA-113 (R-mb-10)
- [ ] SA-131 (R-mb-11)
- [ ] SA-175 (R-mb-12)
- [ ] SA-212 (R-remote)
- [ ] SA-215 (R-s-agents)
- [ ] SA-242 (R-mb-13)
- [ ] SA-099 #4 (R-mb-1，不改 #5)

部署版：562a095f3 (oh my jet)，bin /home/ubuntu/.cargo/bin/ommd，CI run 53024575576。
