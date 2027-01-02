**Task ID:** SA-181
**PR:** #1234 https://github.com/wusung/oh-my-moda/pull/1234
**分支：** SA-181-swe-20263046
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-20263046
**Head：** 8bbe5fa81080d6b67a7aaaba9288afe4ed285445
**標題：** SA-181: 修復 d145/d242 IGNORED 提示缺失（CI build 測試失敗）
**開立：** task_pr.py 2027-01-02 14:52:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-181 task PR 重推（修復 d145/d242 IGNORED 提示缺失，CI build 測試失敗）

- Task ID: SA-181
- 分支: SA-181-swe-20263046
- Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-20263046
- 派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-swe-20263088.md
- Head commits (git log --oneline main..HEAD):
  8bbe5fa81 SA-181: 印段 A 被忽略的 ANTHROPIC_* 提示（修復 d145/d242 IGNORED 缺失）

本次修正：
- crates/oh-my-moda-config/src/credentials.rs：resolve_with 段 A 當未找到可用金鑰但有被忽略的 ANTHROPIC_*（端點非 Anthropic）時，立即印「已忽略 ANTHROPIC_*...」提示（FR-184-08），與 main 版本單一 decide 呼叫的輸出一致。段 C 候選（MODA_API_KEY、setup-token）不會被 decide 忽略，故段 A 一次印足。修復 d145_env_keys::anthropic_key_is_not_sent_to_the_ommd_endpoint 與 d242_key_endpoint::anthropic_key::ac09/ac10/ac14/ac16/falls_through_to_setup_token 在 `assert_eq!(count(stderr, IGNORED), 1)` 處得到 0 的失敗。
- docs/notes/swe/SA-181.md：補 swe-20263088 輪次筆記（結果／根因／教訓）。

僅修本任務問題；退回檔或驗收檔註明「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」的條件不實作，原因已在 PR 說明中說明（本次無此類條件）。

驗收條件：
- module_lint MODULE-LINT OK（已跑，無新違規）。
- quick_test QUICK PASS：
  - oh-my-moda-cli d242_key_endpoint：36 passed, 0 failed（run 53261786932）
  - oh-my-moda-cli d145_env_keys：11 passed, 0 failed（run 53262017118）
  - oh-my-moda-config --lib：1384 passed, 0 failed（run 53262247339）
- 對應 REQ-181 FR-181-01～12、NFR-181-01～05、AC-181-01～11；OQ-4；docs/usage.md 已有 apiKeyHelper 與 CLAUDE_CODE_API_KEY_HELPER_TTL_MS 條目（AC-181-10）。
- FR-181-04（401/403/JWT 重跑）維持留給 PR 2。

不合併、不移除 worktree；重推後由推進器開 review tab，merge-guard／CI／review 通過後由 pr-merge.sh 合併，不自行執行 gh。

**暫緩合併：** lead 審查不通過，見 SA-181-swe-20263046.md 最後一節（2027-01-02）
