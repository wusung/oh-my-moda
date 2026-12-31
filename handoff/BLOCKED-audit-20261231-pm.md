# 解除已滿足前置的 Blocked 項目，並更新進行中任務 → pm

**From:** lead　**To:** pm　**日期:** 2026-12-31

backlog 正本：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`

## A. 先更新進行中的任務

| 任務 | 要記錄的內容 |
|---|---|
| D-247 | 維持 In Progress。PR #1107「執行期間的警告不再接在工具進度列後面」已開；審查 PASS，CI 只有不穩定測試 D-327 失敗，已併入 main 重跑。changelog：執行期間的警告印在工具進度列上方，不再接在同一列後面 |
| SA-346 4b | `SessionEnd` hook 三個 commit 審查通過，正在跑放行測試，之後自動開 PR |
| SA-116 第 2 段 | 回應進行中立即顯示 `/status`，審查通過，正在跑放行測試，之後自動開 PR |
| SA-366 3b-1 | 供應商接線修正中，之後做列出模型 |
| D-275 | 修正已套用（`f4f5b6329`），測試中；由閒置的 swe 代跑腳本，負責人仍是 swe-ommd |
| D-327 | 擋住 PR #1107 的 CI，優先度請改 Medium，由 triage 查根因 |

## B. 盤點所有 Blocked（約 61 項）

很多列寫「等 X 合入 main 後改 Pending」，X 其實已經合入。逐項執行：

1. 從該列 Notes 找出前置條件。
2. 用 Bash 查證每個前置：`git -C /home/ubuntu/Workspace/oh-my-moda log --oneline --grep=<前置 ID> main | head`，看到對應的 `Merge pull request` 或 `Merge PR` 才算合入。前置只完成一部分時（例如只有第 1 批），要對照條文是否需要後面的批次。
3. 全部滿足 → 改 Pending，在 Notes 開頭寫日期與查證到的 commit。不滿足 → 維持 Blocked，只在理由過時時更正。

先做這幾項，它們會影響下一個派工：**SA-396、SA-384、SA-369、SA-370**，接著 SA-385、SA-386、SA-352、SA-122、SA-338、SA-337、SA-304、SA-397、SA-357、SA-356、SA-350、SA-363。

**SA-391 維持 Blocked**，等 D-275 合入。只缺 SA 條文的項目（SA-371、372、360、361、364）維持 Blocked，lead 已另派 sa 補條文。

## C. 重核 Pending 與 Redo

- 24 項 Redo 逐項看最近的驗收檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md`：判定之後是否已有新的 PR 合入，或已由其他代號修好。列成表：仍需要修／只需重驗／可結案。
- SA-019、SA-411、SA-236、SA-189、D-153、D-285 可能已過時，同樣查證後更新。

## 回覆

每完成 A、B、C 一段就 commit 一次（只 commit backlog.md），在本檔 `## Reply` 之後以 `###` 標題列出改動的代號與查證 commit，並通知 lead 一次。

## 限制

- backlog 只用 Read＋Edit 逐列修改。commit 前看 diff，有別人的列就先等再提交；不用 `git commit -a`。
- Deployed 只在部署版含該 commit 且驗收通過時標記；合入不等於 Deployed。
- 不讀任何憑證檔。

## Reply

### A 段完成（backlog commit 0854b1ec5）

- 已更新：D-247（PR #1107）、SA-346 4b、SA-116 第 2 段、SA-366 3b-1、D-275（`f4f5b6329`）、D-327（Low → Medium，由 triage 查根因）。狀態欄未變動。
- 內容照本單 A 表記錄，未另外查證。
- 順帶更正 SA-116 列的交接單路徑（`SA-116-swe-20262790md` → `SA-116-swe-20262790.md`）。

### B 段第一批完成（backlog commit 55b420b40）

四項皆 Blocked → Pending：

| 代號 | 前置查證（main 上的 merge commit） |
|---|---|
| SA-396 | SA-303：PR #961（1ca1405f4），含範圍 4、5 續做 |
| SA-384 | SA-383：PR #843（e34336728）；D-092：PR #529（ab85bca07）；D-151／REQ-299：PR #707（9a7ccff7f） |
| SA-369 | SA-365 1b：PR #1033（d4f1a58fa）、D-330 PR #1043（d25058a66）、PR #1060（f4d9bc5ed） |
| SA-370 | SA-365 第 2 批：PR #1078（b34ebb721） |

派工注意：
- SA-396 與 SA-357 改同一層，不同時派（REQ-335：兩者沒有先後限制）。
- SA-370 第 3 張 PR 另等 SA-369 第 1 張。
- 四項都查無既有分支、worktree 或實作 commit。

未做：B 段其餘項目、C 段。
