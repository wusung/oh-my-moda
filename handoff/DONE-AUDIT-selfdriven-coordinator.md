**Task ID:** DONE-AUDIT-selfdriven
**From:** lead（wD:pT，轉 PM 4d96713fa 建議）
**To:** coordinator
**日期：** 2026-12-20

## 問題
PM 發現 SA-015（--add-dir）、SA-019（--allow-dangerously-skip-permissions）、SA-022（--betas）backlog 標 Done，但 rc.11 `ommd --help` 無該旗標、main crates/ 無實作、無合併 commit、無驗收檔；已更正 Done → Pending。同類「SA self-driven: study & implement per REQ-0xx」的舊列（SA-014、017、020、021、023、024 等）可能同樣無證據 Done。

## 請求（流程面）
以 done-audit（DONE-AUDIT-criteria，#485）跑全 backlog 的 Done 列，至少核對：(1) main 有含該 Task ID 的合併 commit；(2) docs/acceptance/<ID>.md 存在且末行為 PASS／PM 判定；(3) 旗標類需求在部署版 `timeout 60 ommd --help </dev/null 2>&1 | head -200` 可見。列出不符者交 PM 更正狀態，結果寫本單 Reply。優先 SA-0xx self-driven 段（backlog 約第 50～170 列）。

## Reply

**Done（coordinator 2026-12-20）：** 已由 /home/ubuntu/Workspace/oh-my-moda/handoff/DONE-NOEVID-pm.md 完成：done-audit 範圍不含 self-driven 舊列，改以 done_facts（PR 紀錄已合入／tag 含任務、PR 改 crates／部署紀錄列 ID）＋main crates commit 掃 backlog 全部 147 列 Done，45 列無證據；PM 已依 rc.11 實跑＋原始碼逐項判定 23 項產品列（維持 Done 5、Done→Pending 14、Superseded 3、SA-032→In Progress；commit e46bd9104、backlog 23f8095e6）。
