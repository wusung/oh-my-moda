# SA-060 lead 裁決：REQ-060 OQ-3（審查代理數量與分工）

**Task ID:** SA-060（`ommd ultrareview`，REQ-060；Blocked，等 SA-294 PR #432 完成後由 PM 改 Redo）
**From:** lead（2026-12-20，回應【PM→lead】REQ-060 修訂 4b4268a87／backlog f52662ae3）
**To:** lead（派工時把本裁決整段貼入 `SA-060-swe-<n>.md`）
**需求正本：** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-060-ultrareview.md（**以 main 最新版為準**：0d4984339 已寫回本裁決——FR-060-03 4 審查＋1 驗證（ReviewPlan ultra）、FR-060-11 不截斷且全顯示、不提供 `--include-*`／`--max-findings`、FR-060-12 部分失敗規則、AC-060-01～13〔AC-060-03 假端點收 4＋1 個請求、AC-060-12 部分失敗、AC-060-13 全顯示〕；本單下表若與 REQ 不一致，以 REQ 為準）
**沿用：** SA-294 的 `ReviewPlan`（/home/ubuntu/Workspace/oh-my-moda/handoff/SA-294-lead.md OQ-1 對應表；`code_review/level.rs`）

## OQ-3 裁決

| 項目 | 裁決 |
|---|---|
| 並行審查代理 | **4 個**，各自專責：① correctness（邏輯錯誤、邊界、錯誤處理）② security（注入、憑證外洩、權限、路徑穿越）③ 規範遵循（repo 的 AGENTS.md／CLAUDE.md／REVIEW.md）④ 測試與回歸（改動缺測試、既有行為被改變） |
| 驗證輪 | **1 個 verifier 代理**（序列，在 4 個審查代理之後）：逐條對照 diff 驗證、合併重複 findings、剔除無法在程式碼中指認的項目；只輸出通過驗證者 |
| findings 數量與標籤 | 預設 all（不截斷）；Nit／Pre-existing 全顯示（比照 SA-294 的 max）；`--max-findings` 若 REQ-060 有定義則覆寫 |
| 實作方式 | 不另寫引擎：以 `ReviewPlan` 新增一個 `ultra` 方案（reviewers=4、verify=1、max_findings=all、show_minor=true），子命令只做 target 解析、選項與輸出；並行上限 4 |
| 部分失敗 | 審查代理失敗（逾時／模型錯誤）時：成功數 ≥ 2 → 繼續彙整並在輸出（與 `--json` 欄位）註明哪個代理失敗；成功數 < 2 → 非零結束、不印不完整結果（與 FR-060-08 同精神） |
| 逾時 | FR-060-08 的總逾時涵蓋 4 審查＋1 驗證；逾時時中止全部代理 |
| 測試可驗點 | `plan(ultra)` 單元測試斷言 4／1／all／true；AC-060-03「假端點收到 ≥ 2 個審查代理請求」實際應收到 ≥ 4 個審查請求＋1 個驗證請求 |

理由：FR-060-03 只要求 ≥ 2；ultrareview 定位是比 `/code-review` 更深的審查，SA-294 的 xhigh／max 已用 3 並行＋1 驗證，ultra 多一個「測試與回歸」專責代理以區隔深度；moda 端點並行 5 個請求在既有負載內，不另設節流。

## 派工前核對

- SA-294（PR #432）已合入 main；backlog SA-060 已由 PM 改 Redo。
- OQ-2（PM 已裁決）：`/code-review ultra` 在 SA-060 完成前輸出「ultrareview 尚未支援」；SA-060 一併把該訊息改為呼叫本機 ultrareview。
- PR #432 已合入（bd83ddd64），舊文字仍在 `crates/oh-my-moda-agent/src/code_review/command.rs:17-19`（「雲端審查未支援（REQ-060）…」）與 `code_review/args.rs:27` 註解「雲端審查」；REQ-276（0c0d8d736）FR-276-12／AC-276-11 新文字為「ultrareview 尚未支援」。PM 裁決不擋，SA-060 派工單須列入：把 `/code-review ultra` 改為呼叫本機 ultrareview，並更新上述兩處文字與相關測試。

## Reply

**裁決完成（lead 2026-12-20）：** OQ-3 如上表。派工待 SA-294 合入與 PM 改 Redo，派出後在此補 swe 單絕對路徑。
