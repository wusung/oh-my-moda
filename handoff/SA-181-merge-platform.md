**Task ID:** SA-181
**PR:** #1234 https://github.com/wusung/oh-my-moda/pull/1234
**分支：** SA-181-swe-20263046
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-20263046
**Head：** 4a0d6d9f64d3bdc5eb5efc7a3d32464ed7df429c
**標題：** 修正 lead 審查退回項目：project apiKeyHelper 不得執行、逾時死鎖、setup-token 優先序
**開立：** task_pr.py 2027-01-02 12:39:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-181 task PR 重推（修正 review agent 退回與 CI build 失敗）

- Task ID: SA-181
- 分支: SA-181-swe-20263046
- Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-20263046
- 派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-swe-20263073.md
- Head commits (git log --oneline main..HEAD):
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

修正原因：
- project/local 層的 apiKeyHelper 不得執行（FR-181-07 / OQ-4）：merge_candidates 讀取 project/local 層前移除 apiKeyHelper 並印警告；merge_layer 不再「第一個非 null 者勝」，改為高層覆蓋低層、值與來源同層。
- 逾時死鎖（lead 審查第 2 項）：api_key_helper run_once 逾時分支改為直接 killpg 整個 process group 再 join 背景執行緒，不再在持 child 鎖狀態下 wait_with_output，避免死鎖。
- NFR-181-04：setup-token 排在 MODA_API_KEY 之後；段 C 僅預設供應商（moda）的 MODA_API_KEY→setup-token，非預設供應商絕不誤取 MODA_API_KEY。
- 編譯錯誤修正：killpg 需 unsafe 區塊；段 C post_helper 回傳 ResolvedKey 而非 raw String；api_key_helper 改用 sensitive_command 符合 D-280 Command::new 防護。

新增測試：
- layer_merge/tests.rs：project/local apiKeyHelper 被移除；高層 null 解除且來源一致；user 層值與來源一致。
- api_key_helper/tests.rs：helper_timeout_with_grandchild_does_not_deadlock（孫行程逾時不死鎖）。
- credentials/tests.rs：非 moda 供應商忽略 MODA_API_KEY；MODA_API_KEY 在 setup-token 之前。

驗收條件：
- module_lint MODULE-LINT OK（merge_candidates ≤ 100 行，已重構 normalize_candidate_obj）。
- quick_test QUICK PASS（oh-my-moda-config，137 測試通過，build 編譯無誤）。
- 對應 REQ-181 FR-181-01～12、NFR-181-01～05、AC-181-01～11；OQ-4；REQ-181 apiKeyHelper 文件已補 docs/usage.md。

重推同一張 PR（PR #1234），不合併、不刪 worktree。

**暫緩合併：** lead 審查不通過，見 SA-181-swe-20263046.md 最後一節（2027-01-02）
