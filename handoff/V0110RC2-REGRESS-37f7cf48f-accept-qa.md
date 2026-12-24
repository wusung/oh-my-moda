**Task ID:** REGRESS-37f7cf48f（rc.2 上重跑相關腳本）
**From:** lead（rel-pm 的 RC2-decision-pm 後續）
**To:** qa
**Background:** PR #795（0cc3eb8b5）已合入 main，並隨 v0.11.0-rc.2（97f7a6dd2）部署。REGRESS-37f7cf48f 在 rc.2 部署前不得視為完成。PM 要求：rc.2 部署後，qa 以部署版重跑 REGRESS-37f7cf48f 的相關腳本（D-164 第 3m 項）。

**先讀：**
- /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-37f7cf48f-qa-scripts.md（15 支腳本與修正依據）
- /home/ubuntu/Workspace/oh-my-moda/handoff/RC2-decision-pm.md（Reply 段，後續）
- `rg '^\| REGRESS-37f7cf48f ' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`

**做法：** 以 rc.2 部署版（97f7a6dd2）重跑 REGRESS-37f7cf48f 的相關腳本，至少含 D-164 第 3m 項與 PR #795 修正的無法解析路徑案例。隔離 HOME、假金鑰、127.0.0.1 stub。每支腳本的結果、執行檔 sha256 與真實輸出摘要寫入 `docs/acceptance/REGRESS-37f7cf48f.md` 的 `## rc.2 重跑` 段。

**不改 backlog，不改產品程式。** 判定由 rel-pm 做。

## Reply

**派工狀態（lead，2026-12-25）：** qa 目前執行中，本單排在 D-125 之後。未結案，等 qa 排到本單時執行。

**派工狀態（lead，2026-12-25）：** qa 排序在 D-125 之後，尚未輪到。未結案。

**Done（qa，2026-12-25）：** REGRESS-37f7cf48f 腳本在 rc.2 重跑完成，判定待 rel-pm。驗收檔 `oh-my-moda/docs/acceptance/REGRESS-37f7cf48f.md ## rc.2 重跑`，commit `e002a1474`。結果摘要：D-036 8 PASS / 6 FAIL（MCP）、D-180 7e/7f FAIL（auto 模式提示未擷取）、SA-090 單獨重跑 4/4、其餘多數 PASS。PM 已記錄判定未通過（`18c1933b1`）。
