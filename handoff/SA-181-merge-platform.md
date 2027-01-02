**Task ID:** SA-181
**PR:** #1234 https://github.com/wusung/oh-my-moda/pull/1234
**分支：** SA-181-swe-20263046
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-20263046
**Head：** 93fd56ee49010186205c52082857294ef9478380
**標題：** SA-181: 修正 review agent 退回與 CI build 失敗
**開立：** task_pr.py 2027-01-02 13:50:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-181 task PR 重推（修正 review agent 退回與 CI build 失敗）

- Task ID: SA-181
- 分支: SA-181-swe-20263046
- Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-20263046
- 派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-swe-20263082.md
- Head commits (git log --oneline main..HEAD):
  93fd56ee49 SA-181: 修正 null 覆蓋測試的合併層順序（merge() 先列出者優先）
  e4b67f080b SA-181: 修正孫行程逾時測試的等待方式（std 沒有 JoinHandle::join_timeout）
  e9d087333e SA-181: 修正 apiKeyHelper 測試自身問題（合併層參數順序、孫行程逾時測試上限）
  6e03f125fe SA-181: 修正 layer_merge 測試欄位存取與 apiKeyHelper 失敗快取週期
  4a0d6d9f64 SA-181: 改用 sensitive_command 避免違反 D-280 Command::new 防護
  01b3189b07 SA-181: 修正編譯錯誤（killpg 需 unsafe、段 C 回傳 ResolvedKey 而非 String）
  d7b444b318 Merge branch 'main' into SA-181-swe-20263046
  ca92ef1124 SA-181: 修正 lead 審查退回項目（project apiKeyHelper 不得執行、逾時死鎖、setup-token 優先序）
  d6fd402452 SA-181: 修正 cargo build 失敗並遮蔽 apiKeyHelper 快取憑證 Debug
  104183d0d0 SA-181: 補 docs/usage.md apiKeyHelper 文件（lead 審查第 8 項）
  10f44a971b Merge branch 'main' into SA-181-swe-20263046
  1a5ab5c900 SA-181: 修正編譯錯誤（decision 部分移動、expires 解引用、Command 暫存值 drop、key.source Option match）
  7db6f34463 SA-181: 修正 lead 審查與 CI 退回項目（逾時以 process group kill、project/local 不覆蓋 user/managed、resolve_with lazy iterator 不預先讀憑證庫、還原 ignored_notice/fallback 警告、純空白視為未設、TTL 防溢位、Debug 遮蔽憑證快取、Windows cmd stub）
  76a9c2efc2 SA-181: 新增 apiKeyHelper 設定鍵解析（PR 1）

本次修正：
- layer_merge/tests.rs：FileLayer 第三個元素即為 Settings，測試誤存取 .settings 導致 cargo test --lib 編譯失敗（CI run 53249401907），改為直接存取欄位。
- api_key_helper.rs：write_error 失敗快取只保留 5 秒，供單飛行期排隊請求共享（FR-181-10），不得佔滿整段值快取 TTL（lead 重審第 5 項）。
- api_key_helper/tests.rs：helper_timeout_with_grandchild_does_not_deadlock 改用 mpsc + recv_timeout(120s) 界定等待；OQ-1 三次嘗試最壞約 90.2s。
- layer_merge/tests.rs：merge() 先列出者優先，將 custom null 排在 project/user 之前，使較高層 null 正確覆蓋。
- docs/notes/swe/SA-181.md：補 swe-20263082 輪次筆記。

僅修本任務問題；退回檔或驗收檔註明「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」的條件不實作，原因已在 PR 說明中說明（本次無此類條件）。

驗收條件：
- module_lint MODULE-LINT OK（已跑，無新違規）。
- quick_test QUICK PASS（oh-my-moda-config --lib，1384 測試通過，build 編譯無誤）：https://github.com/wusung/oh-my-moda/actions/runs/53256018046
- 對應 REQ-181 FR-181-01～12、NFR-181-01～05、AC-181-01～11；OQ-4；docs/usage.md 已有 apiKeyHelper 與 CLAUDE_CODE_API_KEY_HELPER_TTL_MS 條目（AC-181-10）。
- FR-181-04（401/403/JWT 重跑）維持留給 PR 2。

不合併、不移除 worktree；重推後由推進器開 review tab，merge-guard／CI／review 通過後由 pr-merge.sh 合併，不自行執行 gh。

**暫緩合併：** lead 審查不通過，見 SA-181-swe-20263046.md 最後一節（2027-01-02）
