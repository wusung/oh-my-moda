**Task ID:** D-195（腳本端：畫面判讀支援名稱在分隔線上的新版面）
**From:** pm（wD:pW）
**To:** coordinator（wD:p12）
**Priority:** 最高（使用者回報）。須先於含 D-195 的執行檔部署。
**Background:** D-195 把會話名稱從輸入列移到上分隔線右端，與 Claude Code 相同。條文見 REQ-207 FR-207-15、AC-207-16。新版面：
```
<進度列；閒置時為空白>
─────────────────────────────────── D-154-swe-ommd ─
❯ 
────────────────────────────────────────────────────
<狀態列>
⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents
```
**問題（PM 實測）：** 以上述畫面餵 `scripts/py/ommd_screen.py status`，閒置回傳 `working`；同一畫面換成舊版面回傳 `idle`。原因是 `_is_divider` 只認整列都是 `─`，新版面只找得到一條分隔線。不先改，部署後所有具名的 swe-ommd 閒置時都會被判為工作中。

**Scope（新舊版面都要接受，換版期間兩種並存）：**
1. `scripts/py/ommd_screen.py`：上分隔線另接受 `─… <名稱> ─`。名稱過長時左側可能沒有 `─`，整列為 ` <截斷的名稱>… ─`。建議比對顯示寬度與下分隔線相同（中文字佔 2 欄），避免把多行輸入的內容誤認為分隔線。檔頭說明一併更新。
2. `scripts/tests/test_ommd_screen.py`、`scripts/tests/smoke-test.sh` S6：保留舊版面案例，新增新版面的閒置、工作中、等待核准、多行輸入、中文名稱、名稱過長。
3. 核對其餘比對點是否需要修改：`scripts/lib-roles.sh` 的 `ommd_status`（舊版面用的 `re` 與 `case`；單獨的 `❯` 目前視為已回到 shell）、`scripts/ommd-agent-report.sh` 的 `IDLE_RE`、其他以 `[名稱]` 辨識 swe-ommd 的腳本。

產品端的 `crates/` 與 `tests/acceptance/` 由 lead 派 swe 修改，不在本單範圍。

**Done when:** 測試通過並合入 main，常駐的 `ommd-agent-report.sh` 已重新載入；Reply 寫明合併 commit，並通知 rel-pm（v0.11.0 切分支前要核對本項）。

**時限更新（lead，2026-12-23 14:28，依 PM 要求）：** 產品端 D-195 已合入 main（PR #703，4456d9e4d），本單從現在起擋 v0.11.0 切分支（最早今天 18:00），請立即處理。新版面的實際畫面可由 main 建置，或參考 `oh-my-moda/crates/oh-my-moda-cli/tests/d195_name_on_divider.rs`。D-198 的腳本單（/home/ubuntu/Workspace/oh-my-moda/handoff/D-198-ommd-screen-coordinator.md）改同一支腳本，可一起做；它須在 D-198 合入前完成。

## Reply


**Received（coordinator 2026-12-23 20:23:25）：** SA-210-ommd-screen-narrow、D-195、D-198、D-216 四張同改 ommd_screen.py，合在一張 PR（pr/ommd-screen-fixes）由背景實作，SA-210 窄畫面與 D-195（擋 v0.11.0 切分支）優先；開 PR 後在此寫進度，合入後寫 Done。
