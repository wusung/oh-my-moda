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

### B 段完成（backlog commit 7b3f5945d）

改 Pending（17，各列 Notes 開頭有查證的 PR 與 merge commit）：SA-098（只派第 1 批）、SA-122、SA-138、D-120、SA-304、SA-319、SA-320、SA-337、SA-338、SA-350、SA-352、SA-357、SA-362、SA-363、SA-385、SA-386、SA-406。

只更正理由、仍 Blocked（18）：SA-135、SA-143、SA-356、SA-330、SA-328、SA-339、SA-324、SA-360、SA-371、SA-372、SA-373、SA-137、SA-241、D-278、SA-380、SA-388、SA-410、SA-345。其餘 Blocked 理由仍正確，未改。

派工注意：
- 互斥（改同一層或同一批檔案）：輸入層 SA-396、SA-357、SA-350、SA-098、SA-304；外掛元件 SA-384、SA-385、SA-386；沙箱 SA-337、SA-338、SA-406；設定 `env` SA-319、SA-320。
- SA-357 等 SA-396 合入後才派。
- SA-320 須併做 REQ-323 FR-323-29、30。
- SA-385 開工先重測 `-p "/demo:about"` 的現況。
- SA-363 的原阻擋理由沒寫明，第一批先做 OQ-1 實測。

查證只到「合入 main」，沒有跑測試或實測執行檔。

### C 段完成（backlog commit ddfd2d55f）

**優先處理 SA-063（提為 High）：** `ommd plugin uninstall` 仍以 `remove_dir_all` 刪除 `~/.claude/skills/<外掛名>`（`crates/oh-my-moda-cli/src/commands/plugin/uninstall.rs:62`，PM 讀碼確認），違反 FR-063-05，會刪掉使用者資料。

| 分類 | 代號 | backlog 狀態 |
|---|---|---|
| 仍需要修（Redo 24 之內） | SA-063、SA-050（第 2、3 批可派）、SA-220（可派）、SA-083、SA-134（等 SA-304）、SA-213（由 SA-189） | 維持 Redo；SA-050、SA-220 移除不派工標記 |
| 只需重驗 | CC-ALLTOOLS、SA-201、049、053、082、086、087、118、173、066、D-053、D-081、D-177、SA-253、258 | 改 In Progress，派 qa，不派開發 |
| 只需重驗 | SA-255 | 維持 Redo，重驗 PASS 後再改 |
| 可結案 | SA-039（依 D-089 驗收）、D-218（依 D-283 驗收） | 改 Deployed |

| 可能過時 6 項 | 結論 |
|---|---|
| SA-019、SA-236、SA-189 | 仍需要修；SA-236 去留未裁決前不派 |
| SA-411、D-153 | 只需重驗（派 qa） |
| D-285 | D-284-4 QA 實測涵蓋，尚缺 PM 判定 |

同期採用的條文：SA-371（REQ-397）、SA-372（REQ-398）、SA-360（REQ-399）改 Pending；新增 SA-412（MCP elicitation，等 sa 條文）。D-099 過時的 Notes 已更正。

依據是讀碼與合入關係，沒有跑測試或實測。尚待 PM 判定：SA-137、SA-241、D-263（擋 SA-380）、D-285。SA-172 補測已判定 ACCEPTANCE PASS（部署 f6b02cfa8，commit 0cef3bbc4）。

### 結案（2027-01-01）

**Done：** A～C 段完成。衍生單 `/home/ubuntu/Workspace/oh-my-moda/handoff/ACCEPT-batch-20261231-qa.md` 的待判定項目已判完（最後一批 D-168、D-235、D-236、D-284、SA-188，commit cc31f47cd）。SA-241 為 Superseded，不需判定。
