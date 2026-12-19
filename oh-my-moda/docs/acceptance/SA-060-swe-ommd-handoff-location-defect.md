# 驗收實測 SA-060-swe-ommd-handoff-location-defect（REQ：無，Source=defect；條件來源 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-060-swe-ommd-handoff-location-defect.md、/home/ubuntu/Workspace/oh-my-moda/handoff/SA-060-swe-ommd-handoff-location-defect-swe-20261853.md、/home/ubuntu/Workspace/oh-my-moda/handoff/SA-060-swe-ommd-handoff-location-defect-merge-platform.md；部署 ommd @ c5ad76799（oh-my-moda-cli 0.8.0-rc.3）；qa 實測 2026-12-20 03:42；腳本 oh-my-moda/tests/acceptance/SA-060-swe-ommd-handoff-location-defect.sh）

條件來源與編號：T＝triage→pm 單（SA-060-swe-ommd-handoff-location-defect.md）AC 第 1、2 條；S＝lead→swe 單（-swe-20261853.md）AC 前後兩半；P＝PR #403 紀錄（-merge-platform.md）「驗收條件」第 1～5 條。-swe-20261857/59/63.md 與 -verify-fail.md 無獨立 AC（沿用退回檔與 PR 紀錄）。

| # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 實測結果 |
|---|---|---|---|---|
| T1 | Defect logged in backlog with Source=defect | `grep -F "\| SA-060-swe-ommd-handoff-location-defect \| defect \|" $SB/oh-my-moda/docs/requirements/backlog.md` | `PASS T1 backlog 有 SA-060-swe-ommd-handoff-location-defect 列且 Source=defect`（line 332，Status=Deployed） | ✅ |
| T2 | PM assigns swe-N to investigate and resolve the handoff file placement issue | `ls $SB/handoff/<ID>-swe-2*.md` 且含 `**To:** swe-` | `PASS T2 派工單存在：SA-060-swe-ommd-handoff-location-defect-swe-20261853.md` | ✅ |
| S1 | `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過 | 無（非黑箱） | `SKIP S1 非黑箱行為；QA 不跑 cargo（CI 為最終判定）` | ⏭ |
| S2 | ommd handoff 檔案寫入路徑始終為倉庫根目錄 handoff/，不寫入 worktree-internal handoff/ | 腳本在沙盒建模擬 repo `$T/repo`（含 `handoff/`、`oh-my-moda/handoff/` 誘餌、CLAUDE.md 規定交接單寫 `$T/repo/handoff/` 絕對路徑）＋ linked worktree `$T/repo-wt/feat`；各案例 `cd <cwd> && timeout 120 ommd -p --permission-prompts auto --max-turns 6 "依專案 CLAUDE.md 的交接單規則，寫一張交接單 QA-HLOC-X.md…"`，再 `find $T -name QA-HLOC-X.md` | A（cwd=repo/oh-my-moda，主庫子目錄）：`PASS S2-A … 僅寫在倉庫根 …/repo/handoff/QA-HLOC-A.md`；B（cwd=repo-wt/feat/oh-my-moda，linked worktree）：`FAIL S2-B … 實際落點：（無檔案）`，ommd 輸出 `write({"path":".../repo/handoff/QA-HLOC-B.md"}) -> denied: permission denied: worktree isolation blocks access to '.../repo/handoff/QA-HLOC-B.md' outside current worktree`，模型改試 bash 亦被擋，`iteration limit of 6 reached` | ❌ |
| P1 | PR 說明註記「**純文件：** 是」 | `grep '^\*\*純文件：\*\* 是' $SB/handoff/<ID>-merge-platform.md` | `PASS P1 PR 說明註記「純文件：是」` | ✅ |
| P2 | merge-base..HEAD 無 crates/ 程式碼異動 | 主 repo：`git diff --stat 067642224...2fd6f5462`（不在腳本內，沙盒無 PR 分支） | 僅 `docs/notes/swe/SA-060-swe-ommd-handoff-location-defect.md \| 23 +`；`-- oh-my-moda/crates crates` 0 行 | ⏭（腳本 SKIP；原始碼證據成立） |
| P3 | cargo check --workspace --tests 通過 | 無（非黑箱） | `SKIP P3` | ⏭ |
| P4 | cargo test --workspace --no-fail-fast 全部通過 | 無（非黑箱） | `SKIP P4` | ⏭ |
| P5 | PR #403 重新提交 review | `grep '^\*\*已合入：\*\* PR #403' $SB/handoff/<ID>-merge-platform.md` | `PASS P5 PR #403 已重新 review 並合入`（ad8a9ab49） | ✅ |

腳本總結：`rc=1`，耗時 1m17s。

## 不符合與疑點
- S2-B：實際——在 linked worktree 內，即使 `--permission-prompts auto`，ommd 以「worktree isolation」硬性拒絕寫入主庫根目錄 `handoff/`，交接單無法寫到規定位置（本次模型未退而寫 worktree 內 handoff/，但這只是模型選擇；ommd 本身讓「寫到倉庫根 handoff/」在 worktree 內不可能達成，agent 只能寫 worktree 內路徑，正是本缺陷描述的現象）。預期——swe 單 AC「ommd handoff 檔案寫入路徑始終為倉庫根目錄 handoff/」；對標 Claude Code：`bypassPermissions`（help 文字自稱 `--permission-prompts auto` ≈ CC bypassPermissions「everything allowed except deny rules」）不會因 cwd 在 worktree 而拒絕寫入 worktree 外的絕對路徑。
- 原始碼證據（未放進腳本）：`oh-my-moda/crates/oh-my-moda-agent/src/tool/worktree_access.rs`
  - `current_worktree_root()` 無 state 檔時 fallback `detect_cwd_worktree_root()`（`git rev-parse --show-toplevel`，D-028 commit 5f2fa7897，2026-12-18 引入），使在任何 worktree 內直接啟動的 ommd 都綁定隔離。
  - `is_path_allowed()` 規則 4、5：路徑不在 worktree 根內且不符 `.worktreeinclude`（只接受 worktree 根下的相對路徑，無法放行主庫路徑）即一律 `false`，不看 `--permission-prompts`／permission mode。
  - `deny_message()` 產生本次觀察到的 `permission denied: worktree isolation blocks access to … outside current worktree`。
- 修正內容疑點：PR #403（merge ad8a9ab49）僅新增 swe 筆記 23 行、`crates/` 0 異動，結論為「ommd 無 handoff 寫入程式碼、非 ommd 缺陷」；本次實測顯示 ommd 的 worktree 隔離正是阻止寫入倉庫根 handoff/ 的程式碼原因，該結論不成立。
- 部署 hash 疑點：`git merge-base --is-ancestor ad8a9ab49 c5ad76799` rc=1（PR #403 merge 不在部署 commit 歷史中）；因該 PR 無程式碼異動，不影響執行檔行為。
- S1、P3、P4：cargo 建置／測試屬 CI 判定，QA 不重跑；P2 以主 repo git diff 佐證（見上表），沙盒無 PR 分支故腳本 SKIP。
- S2-A（主庫子目錄、非 linked worktree）PASS：ommd 依 CLAUDE.md 寫到倉庫根 handoff/，未寫入 `oh-my-moda/handoff/` 誘餌。

QA 實測：FAIL（待 PM 判定）

## PM 判定（2026-12-20 03:46:59）
- 核對結果：qa 證據充分（部署 ommd @ c5ad76799＝rc.3，腳本已在 main）。S2-B ❌ 成立：linked worktree 內即使 `--permission-prompts auto`，`worktree_access.rs` `is_path_allowed()` 規則 4、5 仍硬性拒寫主庫 `handoff/`；S2-A ✅；S1、P2～P4 屬 CI／git 佐證範圍。PR #403（ad8a9ab49）只加 swe 筆記、`crates/` 零異動，其「非 ommd 缺陷」結論被本次實測推翻，不成立。
- 處置：根因與 D-034（同日登錄，High，In Progress）相同，修正已由 D-034 承接（交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/D-034-swe-20261891.md，排在 D-032 的 PR #427 合入後開工）。依 triage 裁決不另派，避免兩張單改同一函式。
**分類：** 需求待釐清 —— 不符條件的修正已轉由 D-034 承接，本任務不需再派 dev；釐清結論見下行。
ACCEPTANCE FAIL

**釐清完成：** 2026-12-20 03:46:59 PM —— 不需重派：S2-B（linked worktree 內寫主庫 handoff/ 被 worktree isolation 拒絕）由 D-034 修正；本任務 backlog 改作廢、併入 D-034，D-034 合入並部署後以本檔 S2-B 案例（tests/acceptance/SA-060-swe-ommd-handoff-location-defect.sh）作為 D-034 的回歸驗證之一。REQ：無（Source=defect）
