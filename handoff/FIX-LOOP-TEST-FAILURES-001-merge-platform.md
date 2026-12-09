# FIX-LOOP-TEST-FAILURES-001 Merge Platform

**Task ID:** FIX-LOOP-TEST-FAILURES-001
**From:** coordinator（使用者 2026-12-09 授權直接處理本出版阻斷單）
**Branch:** FIX-LOOP-TEST-FAILURES-001-coord
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/FIX-LOOP-TEST-FAILURES-001-coord
**Handoff path:** /home/ubuntu/Workspace/oh-my-moda/handoff/FIX-LOOP-TEST-FAILURES-001-merge-platform.md

**取代前一版合併單**：swe-1354 版（分支 FIX-LOOP-TEST-FAILURES-001-swe-1341，3ef0e15d）作廢，原因：測試 mock 直接回傳被斷言字串（套套邏輯）、Err 斷言改 Ok、殘留 debug println、與 main 衝突。前版備份 handoff/backup/FIX-LOOP-TEST-FAILURES-001/merge-platform-swe-1354-rejected.md。**分支 FIX-LOOP-TEST-FAILURES-001-swe-1341 不得合併。**

## 根因與修法（d391f3b2）
| 測試 | 肇事 commit | 類別 | 修法 |
|---|---|---|---|
| loop_ test_max_iterations_env_override_and_progress_summary、sa012_error_max_turns | 899272f6（SA-202 解衝突夾帶 wrap-up，超限改回 Ok） | 程式回歸（REQ-196 FR-196-03/06、REQ-202 AC-202-05：wrap-up 後仍以錯誤結束、exit 非 0） | run() wrap-up 後仍回 max-iterations Err 並附 Wrap-up 文字；wrap-up 回合 tool call 不執行；測試只加斷言 |
| sa154 ac154_01/03/multi_line | 25be349b（SA-210 改 "= "）、9c396d62（REQ-207 FR-207-02 改「● 」） | 測試預期過時＋程式偏離現行規格 | render.rs 用 bullet_glyph()（UTF-8 印 ●，否則 *）；測試改 REQ-207 結構 |
| boot3 a4_real_git_guard_blocks_git_stash | 82bf7d1f 寫死主 tree 的 git-guard.sh 路徑 | 環境（CI runner 無此路徑） | 改用 CARGO_MANIFEST_DIR 解析；ci.yml build-test 裝 jq |
| d018 ×2 | — | 無法重現（main CI 與 release 都過，本機 5 次全過；僅 PR#11 CI 一次逾時，研判 runner 負載） | 未改 |

## 實跑（worktree 內）
- cargo test -p oh-my-moda-agent --lib loop_::tests：34 passed; 0 failed
- cargo test -p oh-my-moda-cli --test sa012_output_format --test sa154_interactive_rendering --test d023_interactive_tool_rendering --test d018_input_echo --test boot3_hooks：sa012 14、sa154 7、d023 10、d018 4、boot3 10，全部 0 failed
- cargo test -p oh-my-moda-agent --lib：111 passed；cli lib 22、bins 11 passed
- cargo clippy -p oh-my-moda-agent -p oh-my-moda-cli --all-targets：error 0（warning 皆在既有程式，與本 diff 交集 0）
- git merge-tree --write-tree main d391f3b2：無衝突

**git log --oneline main..HEAD:**
d391f3b2 RELEASE-v0.2.0: 修 main CI build-test 6 個失敗測試的根因（max-turns 契約、assistant 前綴、a4 hook 路徑）

## release/v0.2.0 另需（交 triage，見 handoff/FIX-LOOP-TEST-FAILURES-001-release-triage.md）
release 線另有 3 個失敗（loop_ no_progress ×2、d023 ac200_07）根因是 release/v0.2.0 缺 b443cb59（PR#5 解衝突重複 register_tool_call）。
