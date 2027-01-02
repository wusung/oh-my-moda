**Task ID:** SA-181
**PR:** #1234 https://github.com/wusung/oh-my-moda/pull/1234
**分支：** SA-181-swe-20263046
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-20263046
**Head：** fed5679ad724ea1b9e9d47e9c7b523ec3ac60140
**標題：** SA-181: 修復 d145/d242 IGNORED 提示缺失（CI build 測試失敗）
**開立：** task_pr.py 2027-01-02 16:05:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-181 task PR 重推（併 main 解衝突；修復 d145/d242 IGNORED 提示缺失）

- Task ID: SA-181
- 分支: SA-181-swe-20263046
- Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-20263046
- Head: fed5679ad7（合併 main head 8e48633d7b，並修正與 main 的 scripts/callsites.json 衝突）
- 派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-swe-20263088.md

本次修正：
- 在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-20263046 內 `git merge main`（不 rebase／force），解決 scripts/callsites.json 衝突：保留分支的 `config/api_key_helper.rs` 啟動位置（1 次，FR-181-07），並採用 main 的 `config/env/subprocess.rs` 欄位計數（4）；callsite-lint 通過（OK 58）。
- docs/notes/swe/SA-181.md 補第 5 節 `## 2027-01-02 swe-20263101`：結果（與 main 衝突，引用 SA-181-verify-fail.md 最後一節）、根因（分支切出後 main 已推進；兩邊同改 callsites.json）、教訓（重推前先併 main、不 rebase／force、不用 gh）。
- SA-181 程式碼（api_key_helper.rs、credentials.rs、settings/layer_merge.rs、settings/layer_merge/model_origins.rs、settings.rs、doctor.rs）與 head 8bbe5fa810 狀態一致；各退回項目（30 s 逾時殺 process group、managed 層優先、project/local 剔除並警告、Debug 遮蔽、未設 helper 回歸、ANTHROPIC_* 忽略提示、moda 供應商 env 隔離、失敗快取 5 s、TTL 防溢位、10 s 慢速警告、doctor AccessDenied::Other）已在 prior commits 處理；此次只併 main、不新增行為變更。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-20263046 log --oneline main..HEAD：
  fed5679ad7 SA-181: 併 main 解 scripts/callsites.json 衝突；補 swe-20263101 輪次筆記
  8bbe5fa810 SA-181: 印段 A 被忽略的 ANTHROPIC_* 提示（修復 d145/d242 IGNORED 缺失）
  93fd56ee49 SA-181: 修正 null 覆蓋測試的合併層順序（merge() 先列出者優先）
  e4b67f080b SA-181: 修正孫行程逾時測試的等待方式（std 沒有 JoinHandle::join_timeout）
  e9d087333e SA-181: 修正 apiKeyHelper 測試自身問題（合併層參數順序、孫行程逾時測試上限）
  6e03f125fe SA-181: 修正 layer_merge 測試欄位存取與 apiKeyHelper 失敗快取週期

驗收條件：
- module_lint MODULE-LINT OK（已跑，無新違規；SHRINK 僅為 main 帶入的檔案縮減）。
- quick_test QUICK PASS（GitHub，本次）：
  - oh-my-moda-config --lib sa181_：通過
  - oh-my-moda-config tests/it sa181_：通過
  - oh-my-moda-cli tests/it d145_env_keys：通過
  - oh-my-moda-cli tests/it d242_key_endpoint：通過
- 對應 REQ-181 FR-181-01～12、NFR-181-01～05、AC-181-01～11；OQ-4；docs/usage.md 已有 apiKeyHelper 與 CLAUDE_CODE_API_KEY_HELPER_TTL_MS 條目（AC-181-10）。
- FR-181-04（401/403/JWT 重跑）維持留給 PR 2。

僅修本任務問題；退回檔或驗收檔註明「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」的條件不實作，本次無此類條件。

不合併、不移除 worktree；重推後由推進器開 review tab，merge-guard／CI／review 通過後由 pr-merge.sh 合併，不自行執行 gh。

**暫緩合併：** lead 審查不通過，見 SA-181-swe-20263046.md 最後一節（2027-01-02）
