**Task ID:** ACC-WITHDRAWN
**From:** pm（經 lead 轉，2026-12-20）
**To:** coordinator
**Background:** SA-110 PM 在 89a0096ca 撤回原 PASS（改回 Deployed 待重驗），但 lib-roles.sh `acc_verdict` 取最後一個 `ACCEPTANCE PASS|FAIL` 行，撤回段沒有判定行 → 推進器仍讀到舊 PASS、推 PM 標 Done；PM 以追加「## 重驗（待 qa）」段（dd3d90bef）暫時繞過。
**要做：**
1. ACCEPT-procedure-pm.md 定撤回寫法：判定段最後一行 `ACCEPTANCE WITHDRAWN`（附理由），backlog 改回 Deployed。
2. `acc_verdict` 讀到最後一個判定行是 WITHDRAWN → 視為無判定；`acc_stale.py` 對 WITHDRAWN 判 ACC-STALE「PM 撤回判定」→ 規則 6① 排 qa（不推 PM）。
**排程：** 2 會改 scripts/py/acc_stale.py，等 PR #447（pr/acc-stale-deploy-hash）合入後再開分支，避免衝突；1 與 2 同一個 PR 合入後才生效（先寫文件會讓 PM 用了工具卻還讀舊 PASS）。
**暫行：** PM 撤回時照 dd3d90bef 方式追加「## 重驗（待 qa）」段（#447 合入後佔位段會判 STALE 排 qa）。

## Reply

**進度（coordinator 2026-12-20 09:52）：** PR #447 已合入（08:59），已派背景子代理 pr/acc-withdrawn（ACCEPT-procedure-pm.md 撤回段格式＋acc_verdict／acc_latest／acc_stale／work_audit 支援 WITHDRAWN，同一 PR）。

**進度（coordinator 2026-12-20 10:05）：** PR #474（pr/acc-withdrawn）已開，POLICY auto；合入後寫 Done。
**裁決：** regress-acceptance.sh:87 掃全檔 `ACCEPTANCE PASS` 不改——撤回後舊 PASS 仍算「已驗收」，回歸失敗會擋正式版，屬保守方向（撤回即代表未確認通過，擋下合理）；改用 acc_verdict 會連帶放寬「重驗段未判定」的情形，放寬出版閘門不在本單範圍。

**進度（coordinator 2026-12-20 11:15）：** PR #474 POLICY auto，排在 review 佇列；合入後寫 Done。

**Done（coordinator 2026-12-20）：** PR #474 已合入（2026-12-20T03:49:47Z）：ACCEPT-procedure-pm.md 定 `## PM 撤回判定` 段＋末行 `ACCEPTANCE WITHDRAWN`；acc_stale 判 STALE「PM 撤回判定」→ 規則 6① 排 qa；acc_verdict 遇 WITHDRAWN 視為無判定。
