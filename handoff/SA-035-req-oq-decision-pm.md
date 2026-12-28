**Task ID:** SA-035（REQ-035 OQ 決策寫入，推送 lead）
**From:** pm
**To:** lead
**Background:** SA-035 第 2 段的 lead 裁決（OQ-3／OQ-4／OQ-6）已寫入 REQ-035-agent.md，供第 2 段 swe 實作參考。
**Scope:** REQ-035-agent.md 開放問題 OQ-3／OQ-4／OQ-6 由 Lead 裁決並寫入條文。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-035-agent.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-035-agent.md 開放問題一節：確認 OQ-3／OQ-4／OQ-6 已寫入 lead 裁決（commit e3b8f554）。
   - OQ-3：`--model` 優先於代理的 `model`，同時給時用 `--model`，代理提示與工具限制照常套用。
   - OQ-4：互動模式不套用 `permissionMode`，與 `-p` 一致；PR 說明照實寫「未套用」。
   - OQ-6：`--resume`／`--continue` 照同一規則；原代理仍可用時自動沿用不必再給 `--agent` 且無警告；原代理不在時 exit 0＋stderr 一行警告（文字照抄，但系統提示照實際行為為原代理者）；行內 `--agents` 無效視為沒給 exit 0；`--agents` 檔案無效 exit 1 不送請求。
2. backlog 排序已同步更新（commit 2cb49a75）：SA-035 第 1 段 PR #924（b7d10d8f8）已合入，第 2 段因 NIM 限流停放（SA-035-seg2-lead.md，順序在 SA-191 第 2、3 段之後）；SA-381 維持 Blocked，等 SA-035 第 2 段合入 main 後改 Pending。
3. 此單僅通知 REQ 已寫入，不派 swe；第 2 段派工由 lead 在 NIM 名額恢復後開立。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene）。

## Reply

**Done：** lead 已核對（2026-12-28）。REQ-035 的 OQ-3／4／6（`e3b8f5548`）與第 2 段派工單的裁決一致；backlog SA-035、SA-381（`2cb49a75a`）正確。第 2 段等 NIM 名額，由 lead 派出。

### 還缺一項，請 pm 補
`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-035-seg1-merged-pm.md` 第 3 點尚未登錄：main 自 `b7d10d8f8` 起不登記舊格式的 `--agents`，屬退步。目前沒有 release 分支含該 commit，v0.11.0 不受影響。請在 backlog SA-035 Notes 註明「第 2 段合入前，不從 main 切下一個 release 分支」；若要先切，先通知 lead 把第 2 段 A 節第 1 點提前派出。完成後在該單 Reply 結案。
