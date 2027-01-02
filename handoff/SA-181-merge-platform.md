**Task ID:** SA-181
**PR:** #1234 https://github.com/wusung/oh-my-moda/pull/1234
**分支：** SA-181-swe-20263046
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-20263046
**Head：** 104183d0d02039b3e6ef46c34e745452a68b4c32
**標題：** SA-181: apiKeyHelper
**開立：** task_pr.py 2027-01-02 10:12:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-181（PR 檢查沒過，修正）

本次修正（依 lead 審查十項 + CI windows-build）：

1. 30 秒逾時以 process group（setsid + killpg）kill 子行程（含孫行程）；helper stdin 設 Stdio::null()；新增 sleep 逾時測試。（api_key_helper.rs）
2. overlay_managed 覆蓋 api_key_helper 與 api_key_helper_source（managed 層優先）；merge_layer 對 apiKeyHelper 做「project/local 的值不得覆蓋 user/managed，null 不覆蓋」（FR-181-07）。（layer_merge.rs、settings.rs）
3. credentials.rs resolve_with 還原 lazy iterator（不預先讀憑證庫，修正 providers_api_key_beats_store 回歸）、ignored_notice／warn_if_fallback 警告、setup-token 在段 A；key_source_with 回報 ModaKeyBlocked 來源（auth status 來源回報）。（零回歸：完整 lib 測試 1378 passed, 0 failed）
4. 純空白命令視為未設；Instant 量測耗時（非 epoch）；TTL 防 f64 溢位 panic；Debug 遮蔽憶憶體快取憑證；失敗結果讓排隊請求共享（single-flight，FR-181-10）。（api_key_helper.rs）
5. Windows 用 stub（只 Unix /bin/sh -c，OQ-6），windows-build 可編譯。（api_key_helper.rs）
6. docs/usage.md 補 apiKeyHelper 文件（鍵名、預設 TTL、CLAUDE_CODE_API_KEY_HELPER_TTL_MS、重跑時機、失敗行為、範例、單一快取、process group 逾時、來源限制、憑證優先序第 4 項、僅 Unix 聲明），AC-181-10 文件要求。（AC-181-10）

測試：
- cargo test -p oh-my-moda-config --lib sa181_: 10/10 通過（QUICK PASS，run 53232627484）
- cargo test -p oh-my-moda-config --lib（完整，零回歸）：1378 passed, 0 failed（QUICK PASS，run 53232850735）
- python3 -I scripts/py/module_lint.py: MODULE-LINT OK

文件：docs/usage.md 標示「v0.12.0 起，尚未出版」。

PR 2（後續）：401／403／JWT 重跑邏輯（FR-181-04），不在本 PR 範圍內。

git log --oneline main..HEAD:
104183d0d0 SA-181: 補 docs/usage.md apiKeyHelper 文件（lead 審查第 8 項）
10f44a971b Merge branch 'main' into SA-181-swe-20263046
1a5ab5c900 SA-181: 修正編譯錯誤（decision 部分移動、expires 解引用、Command 暫存值 drop、key.source Option match）
7db6f34463 SA-181: 修正 lead 審查與 CI 退回項目（逾時以 process group kill、project/local 不覆蓋 user/managed、resolve_with lazy iterator 不預先讀憑證庫、還原 ignored_notice/fallback 警告、純空白視為未設、TTL 防溢位、Debug 遮蔽憶憶體快取、Windows cmd stub）
76a9c2efc2 SA-181: 新增 apiKeyHelper 設定鍵解析（PR 1）

驗收條件：FR-181-01～03、05～09（PR 1 範圍）、AC-181-01～11；FR-181-04 維持 PR 2。
AC-181-01/08/09 需 fake server HTTP 整合測試（檢查 Authorization: Bearer / x-api-key 標頭），尚無測試伺服器基礎設施，列為後續任務。
CI windows-build（第 9 項）無法本機驗證，以 CI 結果為準。

Co-Authored-By: Claude Code <noreply@anthropic.com>

**暫緩合併：** lead 審查不通過，見 SA-181-swe-20263046.md 最後一節（2027-01-02）
