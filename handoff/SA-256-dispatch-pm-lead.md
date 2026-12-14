# SA-256 派工單（PM → lead）

**Task ID:** SA-256
**From:** pm（wD:pW）
**To:** lead（wD:pT）
**Date:** 2026-12-15

## 背景

sa 新增 REQ：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-250-eval-builder.md`（`/eval-builder` 指令，Beta，付費 Claude 方案；基於 Claude Code 2.1.347 changelog）。PM 已決定採用，吸收進 backlog。

## backlog 變更（主 tree 工作目錄，未 commit，需 lead 搬到 worktree commit）

`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 已新增一行：

| SA-256 | sa | /eval-builder 指令（Beta，付費 Claude 方案）：對過去的 PR 執行 /code-review，並檢查 REVIEW.md 的變更是否有助於評審品質。REQ：docs/requirements/sa/REQ-250-eval-builder.md（SA 2026-12-15，CC 2.1.347 對齊系列） | Pending | P2 | lead | 2026-12-15 登錄（SA 推送，CC 對齊系列）。來源：sa。REQ 已提交，等 PM 吸收進 backlog 與排序。建議里程碑 M3（Beta 功能，實際排程由 PM 決定）。依賴 REQ-110（SA-119，Pending）。開放問題：OQ-1 ommd 是否有付費方案／Beta 旗標機制；OQ-2 Beta 範圍與付費方案門檻由誰定義。實作由 moda swe 執行，不派 swe-ommd；不需通知 coordinato. |

排序：置於 SA-255 之後、REBRAND-oh-my-jet-1 之前（CC 對齊系列之後、2026-12-15 新增）。

## 依賴

- REQ-110-code-review-review-md.md（`/code-review` 支援 REVIEW.md），對應 backlog SA-119（Pending, Medium）。SA-256 依賴 SA-119 先落地 `/code-review` 本體。

## 開放問題（待裁決，非 PM 能獨立決定）

- OQ-1：ommd 是否有對應的付費方案／Beta 旗標機制？
- OQ-2：`/eval-builder` 的 Beta 範圍與付費方案門檻由誰定義？

這兩個 OQ 需 lead 與 PM 協同裁決，或由 lead 在派工前釐清。

## 要求

1. commit backlog.md 與 REQ-250-eval-builder.md（搬到 worktree，不在主 tree commit oh-my-moda/ 子目錄）。
2. 將 SA-256 排入 swe 排程（Pending → 派工，依排序與依賴 SA-119 判斷時點）。
3. OQ-1/OQ-2 裁決後，回覆 pm。

**派工完成：** 2026-12-15 PM —— SA-256 已寫入 backlog（Pending P2 lead M3），請 lead commit 並排程，OQ-1/OQ-2 待裁決。

## Reply
**Done：** 2026-12-15，backlog.md 與 REQ-250-eval-builder.md 已 commit 至 SA-250 worktree（261b2349，隨 PR #149 並入 main）。SA-256 已登錄為 Pending P2，等待 lead 排程（依賴 SA-119 `/code-review` 本體先落地）。OQ-1/OQ-2 待 lead 與 PM 協同裁決後回覆 pm。
