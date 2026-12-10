**Task ID:** REFAC-001-coord
**PR:** #45 https://github.com/wusung/oh-my-moda/pull/45
**分支：** REFAC-001-coord
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/REFAC-001-coord
**Head：** 3132146db00abdcb9e4a7bc2b67bd9453cd5b0bb
**標題：** REFAC-001：檔內測試外移（純搬移）
**開立：** task_pr.py 2026-12-10 13:01:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**大量刪除：** 純搬移。11 個檔的檔內 `#[cfg(test)] mod tests { … }` 整段移到同名子目錄的 `tests.rs`（刪 4806／增 4795，差額為原 `mod tests {`／`}` 包裝行與縮排變化）。CI nextest 560 passed／10 skipped 與 main b43d1032 相同，排序後的 560 筆測試清單 diff 為空；用新檔回填可位元相同重建原 src（11/11）。

**Task ID:** REFAC-001
**Branch:** REFAC-001-coord
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/REFAC-001-coord

## 內容
純搬移，不改行為。將 `#[cfg(test)] mod tests { ... }` 外移為子模組檔，原處改為 `#[cfg(test)] mod tests;`；測試仍為原模組子模組（`use super::*` 與私有存取不變，測試路徑 `tests::*` 不變）。

| 原檔（區塊行號） | 新檔 | 原檔行數 前→後 | 新檔行數 | 測試數 |
|---|---|---|---|---|
| config/src/settings.rs (1542-2909) | config/src/settings/tests.rs | 2909→1543 | 1365 | 69 |
| agent/src/loop_.rs (1374-2351) | agent/src/loop_/tests.rs | 2351→1375 | 975 | 34 |
| agent/src/agent.rs (672-784) | agent/src/agent/tests.rs | 784→673 | 110 | 2 |
| cli/src/main.rs (5248-5304) | cli/src/tests.rs | 5304→5249 | 54 | 6 |
| config/src/permission.rs (426-1334) | config/src/permission/tests.rs | 1334→427 | 906 | 30 |
| config/src/permission_rules.rs (703-1170) | config/src/permission_rules/tests.rs | 1170→704 | 465 | 31 |
| hooks/src/hook.rs (334-541) | hooks/src/hook/tests.rs | 541→335 | 205 | 13 |
| agent/src/tool/memory.rs (379-600) | agent/src/tool/memory/tests.rs | 600→380 | 219 | 11 |
| agent/src/history.rs (335-508) | agent/src/history/tests.rs | 508→336 | 171 | 13 |
| agent/src/skills.rs (338-502) | agent/src/skills/tests.rs | 502→339 | 162 | 11 |
| agent/src/claude_md.rs (120-274) | agent/src/claude_md/tests.rs | 274→121 | 152 | 8 |

範圍：指定 4 檔＋其餘檔內測試 >150 行者（startup.rs 149 行等未搬）。

## 搬移方式與本機驗證
- 腳本依行號切出區塊本體，去除一層縮排；raw string 內的 31 行（settings）與 1 行頂格註解（agent.rs）保留原樣，不改字串常值。
- 逐行檢查：新檔每行 == 原行 或 `"    " + 新行` == 原行；以新檔回填可重建原 src 檔（11/11 位元相同）。
- 非空行總數 4412 → 4412。
- 無 `include_str!`／`file!()`／`#[path]` 等受檔案位置影響的巨集。
- 未跑 `cargo fmt --all`（main 本身非 fmt-clean，fmt job 為不阻擋）。

## 驗證計畫（CI）
- build-test／lint／windows-build 通過。
- build-test log 的通過測試數與 main 最近成功 run（b43d1032，run 48474905110）一致。

**已合入：** PR #45 cc16cb349cab2c69644f22e1d51a10bbae8aab17（pr_merge.py）
## 封存（lead，2026-12-10）
理由：分支 REFAC-001-coord 已合入 main (見 commit cc16cb34)，無需保留合併單。
