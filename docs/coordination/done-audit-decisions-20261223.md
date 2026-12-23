# Done 稽核裁決（lead，2026-12-23）

對象：/home/ubuntu/Workspace/oh-my-moda/docs/coordination/done-audit.md（2026-12-23 10:00:34，main e67bc36da），①～⑥ 不一致 30 項。

**結論：30 項全部維持 Done，不派 swe。** 核對方式：`git log <main／v0.8.0-rc.20／v0.9.0-rc.9／c840e208b> --grep=<ID> -- oh-my-moda/crates`、`git cherry main <殘留分支>`、backlog 的 PM 判定。

| 類別 | ID | 理由 |
|---|---|---|
| 以出版分支修正的缺陷（②③④⑤⑥） | D-122 D-123 D-128 D-164 D-165 | 修正經 `RELEASE-v0.8.0-*` 的 PR 合入 main（#618、#628、#617、#656），PR 紀錄檔名不是任務 ID，所以 ②③⑤⑥ 找不到。修正在 main 與三條版本線都查得到 commit；D-122 是例外，v0.8.0 才有缺陷，main 與另兩線只有回歸測試。PM 已判定 PASS：D-122 為 v0.8.0-rc.17；D-123、D-128、D-164、D-165 為三線各自驗收 |
| 只限 v0.8.0 的修正（①～⑥） | D-160 | main 由 SA-203 修正，只有 v0.8.0 需要補，所以 main 沒有 commit。`c5c148326` 在 v0.8.0-rc.20 內；PM 於 v0.8.0-rc.19 判定 PASS |
| 只有 ④：backport 分支 | D-060 D-137 SA-043 SA-110 SA-111 | v0.8.0／v0.9.0／v0.10.0 尚未發正式版，backport 分支要保留到正式版發出 |
| 只有 ④：backport 分支與已合入的 swe 分支 | D-100 SA-102 SA-202 SA-210 | backport 分支同上；swe 分支是先前各輪留下的，任務已由其他 PR 合入並驗收 |
| 只有 ④：舊 swe 或稽核分支 | D-020 D-083 SA-073 SA-074 SA-091 SA-104 SA-175 SA-206 SA-212 | 任務已合入、部署並判定 PASS。D-020、D-083 的分支沒有 main 以外的 commit；其餘有部分分支仍有 main 沒有的 commit（筆記、舊輪次的實作），由 coordinator 清理，刪除前先看內容。SA-091 的 ⑦ ❌ 是最新一段為 v0.8.0 線 FAIL；PM 已判定 v0.9.0-rc.8 PASS，v0.8.0 列已知限制 |
| 只改測試 | D-017 | 測試的偶發 ETXTBSY，沒有產品行為，不需要測試報告與 QA 報告；docs/acceptance/D-017.md 有驗收 |
| PR 以其他 ID 合入 | SA-131 | 實作在 PR #389（標題為 SA-122，7335d1f50）合入，所以 ②③⑤ 找不到；⑥⑦ ✅ |
| 舊流程或非程式任務 | D-014 D-029 SA-007 SA-059 | 沿用 2026-12-20 裁決：D-014 結案為非產品缺陷；SA-007、SA-059 是 12-05 前的舊流程，當時已部署並驗收；D-029 是 worktree 狀態，沒有程式碼，①～③、⑤～⑦ 都不適用 |

SA-221 只有 ⑦ ❌，不在 30 項內：最新一段是 v0.8.0 線 FAIL（PR #462 沒有帶入該線），PM 已判定 v0.9.0 起 PASS，v0.8.0 列已知限制，維持 Done。

稽核條件的誤判另開 /home/ubuntu/Workspace/oh-my-moda/handoff/DONE-AUDIT-release-lines-coordinator.md。
