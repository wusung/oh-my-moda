**Task ID:** SA-181
**PR:** #1234 https://github.com/wusung/oh-my-moda/pull/1234
**分支：** SA-181-swe-20263046
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-20263046
**Head：** d6fd40245287b60c5507c1b7ebabd90b1a721f8f
**標題：** 修正 cargo build 失敗並遮蔽 apiKeyHelper 快取憑證
**開立：** task_pr.py 2027-01-02 11:24:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-181（PR 檢查沒過，修正）

本次修正（head d6fd402452，依 SA-181-verify-fail.md 導向；只修本任務的問題）：

1. doctor.rs：endpoint_problem() match 新增 `Some(AccessDenied::Other(e))` 分支，oh-my-moda-cli `cargo build` 編譯通過（之前 E0004 non-exhaustive patterns；main 合入後 AccessDenied 新增 Other 變體，未處理即編譯失敗）。
2. api_key_helper.rs：HelperCache／ApiKeyHelper 改為手動 Debug，快取憑證值不經 `{:?}` 印出（FR-181-09，lead 審查第 1 項安全缺陷）。
3. docs/notes/swe/SA-181.md 補本輪筆記（結果／根因／教訓，與修正同一個 commit）。

分支：SA-181-swe-20263046
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-20263046
驗證：cargo check --workspace 通過；quick_test test oh-my-moda-config --lib sa181_ QUICK PASS（run 53241473919，4 passed, 0 failed）；python3 -I scripts/py/module_lint.py MODULE-LINT OK。

git log --oneline main..HEAD：
d6fd402452 SA-181: 修正 cargo build 失敗並遮蔽 apiKeyHelper 快取憑證 Debug
104183d0d0 SA-181: 補 docs/usage.md apiKeyHelper 文件（lead 審查第 8 項）
10f44a971b Merge branch 'main' into SA-181-swe-20263046
1a5ab5c900 SA-181: 修正編譯錯誤（decision 部分移動、expires 解引用、Command 暫存值 drop、key.source Option match）
7db6f34463 SA-181: 修正 lead 審查與 CI 退回項目（逾時以 process group kill、project/local 不覆蓋 user/managed、resolve_with lazy iterator 不預先讀憑證庫、還原 ignored_notice/fallback 警告、純空白視為未設、TTL 防溢位、Debug 遮蔽憑證快取、Windows cmd stub）
76a9c2efc2 SA-181: 新增 apiKeyHelper 設定鍵解析（PR 1）

驗收條件：FR-181-01～03、05～09（PR 1 範圍）、AC-181-01～11；FR-181-04 維持 PR 2。AC-181-01/08/09 需 fake server HTTP 整合測試，尚無測試伺服器基礎設施，列為後續任務。CI windows-build 無法本機驗證，以 CI 結果為準。

Co-Authored-By: Claude Code <noreply@anthropic.com>

**暫緩合併：** lead 審查不通過，見 SA-181-swe-20263046.md 最後一節（2027-01-02）
