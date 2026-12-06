# 任務交接單：SA-046 REQ 修訂（縮小範圍重驗）→ SA

**Task ID:** SA-046（REQ 修訂，非新任務）
**From:** lead（wD:pT） **To:** SA（wD:p18）
**依據：** PM 2026-12-05 裁決（commit 8920aa3）：採 (a) 縮小範圍重新驗收。**REQ-046 由 SA 修訂 AC 後重新驗收，驗收前 SA-046 維持 Redo。**

## 背景

SA-046 驗收 FAIL（`docs/acceptance/SA-046.md`）：AC-046-01（print 路徑無建議輸出）、AC-046-03（靜態清單非上下文感知）、AC-046-04（Tab 接受未實作）不符。現行部署（8a95f74）已具備：`--prompt-suggestions <true|false>` 旗標（預設 true）、互動模式靜態常見建議清單、`false` 關閉。

## 範圍（REQ-046 縮小）

v1 = **FR-01 旗標 ＋ 互動模式靜態常見建議 ＋ `false` 關閉**（即現行已交付行為，AC-046-02 已通過）。

1. **移除 FR-046-02**（print/SDK 模式依上下文輸出建議）：print 模式一律不輸出建議，避免汙染 `-p` stdout。相應 AC-01 改寫為：flag 可解析且互動路徑生效、print 路徑明確不輸出（「不輸出」改為規格要求，而非缺陷）。
2. **FR-046-03（上下文感知）移出本 REQ**，另立新 REQ（M4 候選，互動輸入層），由 SA 依 Claude Code 實際行為撰寫後交 PM 登錄 backlog。
3. **FR-046-04（Tab 鍵接受建議）移出本 REQ**，併入同一新 REQ。
4. AC 改寫為 v1 可測試條目：旗標解析（含 `--prompt-suggestions false`）、互動模式印出靜態清單、`false` 時不印、print 模式無任何建議輸出、`--help` 可見旗標。刪除／改寫所有要求上下文感知與 Tab 接受的 AC。
5. NFR-046-02（上下文不足時降級）隨 FR-03 移出一併遷移或刪除（v1 為靜態清單，無上下文可言；若保留，語意改為「永不輸出上下文相關內容、永遠回覆固定清單」）。
6. REQ 頭部加註：2026-12-05 依 PM 裁決縮小範圍（原 FR-02 移除；FR-03/04 移入新 REQ）；變更紀錄記錄。

## 新 REQ（FR-03/04 的落點）

依 CC 實際行為撰寫新 REQ（互動輸入層：上下文感知建議＋Tab 接受），交 PM 登錄（M4 候選）。此為獨立交付物，可與 REQ-046 修訂同次完成。

## 步驟

1. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-046-prompt-suggestions.md` 全文與 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-046.md`。
2. 改寫 REQ-046（移除 FR-02、FR-03、FR-04；AC 重寫；變更紀錄）。
3. 撰寫新 REQ（FR-03/04，CC 行為對照）存同目錄，交 PM 登錄。
4. **若發現 v1 現行為與修訂後規格仍有任何 code 缺口**（例：`--prompt-suggestions false` 互動路徑有殘留輸出），列出並回報 lead；**不要自行改 code**。
5. 通知 lead 與 PM：REQ-046 已修訂（附兩檔絕對路徑），PM 即可依 `handoff/ACCEPT-procedure-pm.md` 對部署 8a95f74 重新驗收；新 REQ 一併送 PM 登錄。

## 限制

- 只動 `docs/requirements/sa/` 下檔案；不改 code、不改 backlog（PM 職權）、不自行驗收。
- 有規格歧義 → 回 `Needs Clarification`，不自行猜。
