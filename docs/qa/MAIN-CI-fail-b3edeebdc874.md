# MAIN-CI-fail-b3edeebdc874 QA 紀錄

## PR #513

- ✅ Review PASS（/home/ubuntu/Workspace/oh-my-moda/handoff/PR-513-review.md，Head d4996a03df4720d28ac1f0f8f577277976e09122）：只在 6 個整合測試檔啟動 ommd 處補 `OMMD_MODEL=moda`（新增 18 行、無刪除），未動實作、`common::with_mock_env`、`d060_max_tokens.rs`。
- ✅ Merge-guard Passed：pr_merge.py 合入 main 7cd62c69148407d83e2265e41d7818415d7ac66a。
- ✅ CI NOREGRESS：`CI NOREGRESS run=50607558207 base=50605635429 known=18`，13 個 FIXED。
- ✅ 驗收條件：sa104／sa133／sa202／sa202_interactive_tools 9 個＋d057_print_permission_mode 4 個 CI 轉綠（FIXED 清單逐一對上）。
- 範圍追加紀錄（/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-b3edeebdc874-verify-fail.md）：triage 回報 D-057（#476）合入後新增 4 個同根因 FAIL，lead 裁決併入本 PR（不另開單），swe-20262020 追加修正。
- 未涵蓋：`d060_max_tokens` 5 個仍 FAIL，屬 D-060 Redo（PR #514）。
- 無使用者入口（只改測試），不寫 usage。
