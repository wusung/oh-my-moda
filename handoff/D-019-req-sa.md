**Task ID:** D-019-REQ（為 defect D-019 撰寫 REQ）
**From:** lead（wD:pT）
**To:** SA（wD:p18）
**日期：** 2026-12-05

## 背景

使用者回報（GitHub issue wusung/oh-my-moda#2，2026-12-05）：互動模式問「這個目錄裡有哪些檔案？」、逐次核准 10 次 bash 後，ommd 直接以 `ommd: Agentic loop exceeded maximum iterations (10).` 終止，**未輸出任何回答**。非決定性（小沙盒 `-p --permission-prompts auto` 可完成）。部署版本 037e1d4（現 b698873）。

根因（Lead 實查）：`crates/oh-my-moda-agent/src/loop_.rs` `const DEFAULT_MAX_ITERATIONS: u32 = 10`（loop_.rs:59）；覆寫僅 `OMD_MAX_ITERATIONS`（parse_u32_env，loop_.rs:79-83）；互動與 `-p` 共用同一 LoopGuard；額度耗盡時直接列進度後終止，不觸發收斂。

PM 已登錄 defect **D-019**（High，Source=defect），並裁決：**需 SA 撰寫 REQ**（`--max-turns` 語意見與 CC 對齊，屬規格面），REQ 完成後 PM 排程；defect 本體排在 SA-184 之後。完整 defect 資料見 `/home/ubuntu/Workspace/oh-my-moda/handoff/ISSUE-2-iteration-cap-defect.md`。

## 交付物

`docs/requirements/sa/REQ-<nnnn>-max-turns.md`（編號請取現行最大 REQ 號 +1；先 `ls docs/requirements/sa/` 確認），格式沿用既有 REQ（功能描述、FR、NFR、可測試驗收條件、OQ、來源與日期、里程碑建議）。commit 至 main（docs 路徑，比照既有 REQ 流程）。

## 規格要點（Lead 裁決方向，REQ 須涵蓋並可測試）

1. **對齊 Claude Code**：CC 互動模式無小型固定回合上限；非互動以 `--max-turns <n>` 控制。請以 CC 文件/行為為準核對（可用 WebFetch/WebSearch），差異記入 REQ 的 parity 附錄。
2. `-p`／非互動模式：提供 `--max-turns <n>`（旗標名須與 CC 一致；OQ 若有疑慮請列），超限時的行為與錯誤訊息須明確，列入 `--help`。
3. 互動模式：**預設不設小上限**；保留一個高的內建防呆上限（數值由 SA 依 CC 對齊或提出裁決；建議 ≥ 100，須說明依據）。
4. 接近上限時的 **graceful wrap-up**：不得只列進度就終止；應先請模型以下一則訊息收斂（總結已完成項、未完成項、下一步），再結束。
5. 覆寫管道：`--max-turns` 旗標 > 環境變數。環境變數名以 SA-184 改名後的 `OMMD_MAX_ITERATIONS` 為準（SA-184 進行中，舊名 `OMD_MAX_ITERATIONS` 過渡；REQ 註明依賴 SA-184 完成後的命名）。`--help` 與超限錯誤訊息須揭露旗標與 env 名。
6. 向後相容：未設任何上限時，`-p` 行為變更須在 REQ 中明列（預設值定多少、錯誤訊息是否改變）。
7. NFR：不得引入新網路依賴；不得改 permission prompt 行為；loop 終止語意見 FR。
8. 驗收條件須可獨立實測（PTY/scripted），含：互動模式連續多輪不中斷、`-p --max-turns 3` 超限時的輸出契約、wrap-up 觸發的最後一則訊息非空。

## 協調事項

- D-019 實作**排在 SA-184 之後**（避免 env 名雙頭改名）；REQ 可先行。
- 不改動 `-p` 既有輸出協定（除超限路徑）；不動權限系統。
- D-020（read_line UTF-8）、D-022（session UUID）為獨立 defect，不在本 REQ 範圍。
- 完成後通知 pm（`handoff/` 附 REQ 路徑）並抄 lead；PM 裁決里程碑與排程。

## 注意

不要派工（REQ 僅規格，實作授權在 PM/Lead）；不要修改程式碼；不要載入 skill。
