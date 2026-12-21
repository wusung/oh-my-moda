**Task ID:** D-060
**PR:** #540 https://github.com/wusung/oh-my-moda/pull/540
**分支：** D-060-swe-20262062
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0
**Head：** d79c817d6a9e02243a17925eadb73ce10c0fba86
**標題：** backport v0.8.0 與 main 對齊（重推 PR #540，純文件任務）
**開立：** task_pr.py 2026-12-21 08:45:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-060 backport v0.8.0 與 main 對齊（重推 PR #540，純文件任務）

- Task ID：D-060
- 分支：D-060-swe-20262062
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0
- 派工單：handoff/D-060-swe-20262127.md
- 本次修正：`git merge main` 將分支與目前 main（4ace503aa）對齊（不 rebase／force）；解決 11 個衝突檔並以 main 版本精確還原所有非筆記檔（handoff/、docs/、oh-my-moda/crates/、scripts/ 等），使分支 tree 與 main 僅差 docs/notes/swe/D-060.md；補寫 docs/notes/swe/D-060.md `## 2026-12-21 swe-20262127` 節（結果／根因／教訓）。本地驗證：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 與主線既有紅燈一致（oh-my-moda-agent --lib auth×3/loop_×1、--bin ommd auth_status×3），純文件任務 crates/ 無程式碼異動，非本任務回歸；CI 仍為最終判定。
- 原因：PR #540 merge-guard FAIL（純文件標記缺失；task PR 不得改 handoff/），分類實作缺陷；本輪僅修 PR 說明與筆記，並修正 merge 衝突殘留。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0 log --oneline main..HEAD`:
  d79c817d6 D-060: 將分支 tree 與 main 對齊，僅保留 docs/notes/swe/D-060.md 筆記差異（純文件任務）
  520827ddc D-060: 補寄 docs/notes/swe/D-060.md 2026-12-21 swe-20262127 筆記（純文件任務）
  cbd79db85 D-060: 將分支 tree 與 main 對齊，僅保留 docs/notes/swe/D-060.md 筆記差異（純文件任務）
  1acdb2cc0 D-060: 將分支 tree 與 main 對齊，僅保留 docs/notes/swe/D-060.md 筆記差異（純文件任務）
  ce4b95a55 D-060: 還原非筆記檔至 main 版本，使分支 tree 與 main 僅差 docs/notes/swe/D-060.md（git merge main 衝突解決誤保留分支舊版，現修正）
  529911064 D-060: 補寫 docs/notes/swe/D-060.md swe-20262103 節（PR #540 merge-guard 純文件標記修正；分支已 git merge main 對齊）
  ee7831126 Merge branch 'main' into D-060-swe-20262062
  5eb72a31b D-060: 併入 main 對齊分支；分支 tree 與 main 僅差 docs/notes/swe/D-060.md 筆記（新增 2026-12-21 swe-20262099 段，純文件任務）
  10c564c89 D-060: 將合併 main 帶入的非 D-060 變更（docs/bootstrap/ommd-watch.md、instance/tests.rs、instance.rs、MAIN-CI-fail-7f61bcab4065.md、及全部 handoff/）還原到 main 版本；分支 tree 與 main 僅差 docs/notes/swe/D-060.md 筆記（純文件任務）。merge-guard 前次 FAIL 原因已修正：PR 說明註明「**純文件：** 是」。
  bf8489009 D-060: task PR 不得改 handoff/，將合併 main 帶入的 handoff/ 變更還原到 main 版本；分支 tree 與 main 僅差 docs/notes/swe/D-060.md 筆記（純文件任務）。merge-guard 前次 FAIL 原因已修正：PR 說明註明「**純文件：** 是」。
  a8d3f8852 D-060: 合併 main 解決 PR #540 與 main 的合併衝突；D-060 程式碼 (904d240) 已併入 main，分支 tree 與 main 僅差 docs/notes/swe/D-060.md 筆記（新增 2026-12-21 swe-20262091 段）。本地驗證：cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast 與主線既有紅燈一致（oh-my-moda-agent --lib auth×3/loop_×1、--bin ommd auth_status×3；d018_input_echo 4 passed），其餘為 main 既有程式碼行為，非本任務回歸；CI 為最終判定。
  62dbb2b78 D-060: 解決 PR #540 與 main 的合併衝突；D-060 程式碼 (904d240) 已併入 main (fe09fa9ee)，分支 tree 對齊 main；僅保留 docs/notes/swe/D-060.md 筆記
  00f4fcdca Merge pull request #514 from wusung/D-060-swe-20262003
  ce675cd8a Merge branch 'SA-074-backport-v0.8.0' into release/v0.8.0（backport SA-074）
  21dfa2486 SA-074 backport v0.8.0: --run --print 初始 prompt 送模型與提示列 Ctrl+C（cherry-pick #519）
  6ea70c357 Merge pull request #516 from wusung/SA-073-swe-20262015
  ecabb7cb9 Merge branch 'D-057-backport-v0.8.0' into release/v0.8.0（backport D-057）
  88ec69080 Merge branch 'D-064-backport-v0.8.0' into release/v0.8.0（backport D-064）
  440e21e8e D-057 backport: d057_print_permission_mode 測試補設模型（D-064 起未設模型不送請求）
  00a0934f9 Merge pull request #476 from wusung/D-057-swe-20261936
  91db80014 D-064 backport: d060_max_tokens 測試補設模型（D-064 起未設模型不送請求）
  2ceeb22f2 Merge PR #497 merge bbdd97e into main（本機 main 同步，pr_merge.py）
  70759a22c D-064 backport: d060_max_tokens 測試補設模型（D-064 起未設模型不送請求）
  d91b8bca8 Merge PR #497 merge bbdd97e into main（本機 main 同步，pr_merge.py）
  1ba65d1cf Merge pull request #487 from wusung/D-060-swe-20261951
  cfb2fef21 Merge pull request #493 from wusung/SA-203-swe-20261963
  8839bd148 Merge branch 'D-058-backport-v0.8.0' into release/v0.8.0（backport D-058）
  00ce5f44a Merge pull request #477 from wusung/D-058-swe-20261940
  a099376c0 Merge branch 'D-062-backport-v0.8.0' into release/v0.8.0（backport D-062）
  a8613bfc9 Merge pull request #482 from wusung/D-049-swe-20261945
  37b4cfce1 Merge pull request #478 from wusung/D-059-swe-20261941
  58304c259 D-062 backport: OMMD-UTF8-ERROR Redo（PR #472）grep 非 UTF-8 處理
  dba4c573a Merge pull request #401 from wusung/OMMD-UTF8-ERROR-swe-20261850
  9849181ee Merge branch 'D-056-backport-v0.8.0' into release/v0.8.0（backport D-056）
  cfbcfd829 Merge pull request #467 from wusung/D-055-swe-20261926
  53c909803 Merge pull request #468 from wusung/D-056-swe-20261928
  00525cb26 Merge branch 'D-036-backport-v0.8.0' into release/v0.8.0（backport D-036）
  0fd9c975a Merge branch 'D-048-backport-v0.8.0' into release/v0.8.0（backport D-048）
  e877504dc Merge pull request #459 from wusung/D-051-swe-20261919
  3afcbc657 Merge branch 'D-038-backport-v0.8.0' into release/v0.8.0（backport D-038）
  c0f53ee95 D-036 backport: deny.toml 補 oh-my-moda-mcp 授權宣告與 MIT-0（取自 79276fb）
  6d90b8b84 Merge pull request #456 from wusung/D-036-swe-20261917
  49d0b23dd Merge pull request #457 from wusung/D-048-swe-20261914
  4e4ca218b Merge pull request #444 from wusung/D-038-swe-20261905
  82b21a054 Merge pull request #458 from wusung/SA-065-swe-20261918
  ce95c89f4 Merge branch 'D-040-backport-v0.8.0' into release/v0.8.0（backport D-040）
  fb00e14d6 Merge pull request #443 from wusung/SA-176-swe-20261904
  63ce21e65 Merge branch 'SA-196-backport-v0.8.0' into release/v0.8.0（backport SA-196）
  ee9c90192 Merge pull request #439 from wusung/D-034-swe-20261901
  17172fdb1 Merge pull request #430 from wusung/D-035-swe-20261892
  c6171d1b4 Merge pull request #442 from wusung/D-040-swe-20261902
  9eb304dfd Merge pull request #440 from wusung/SA-196-swe-20261899
  c01e74c31 Merge pull request #438 from wusung/D-037-swe-20261900
  3d9fc76c9 Merge pull request #434 from wusung/D-036-swe-20261895
  8c0ebc370 Merge branch 'SA-103-backport-v0.8.0' into release/v0.8.0（backport SA-103）
  88cc5e611 Merge pull request #431 from wusung/SA-273-swe-20261893
  efddc7816 Merge branch 'SA-090-backport-v0.8.0' into release/v0.8.0（backport SA-090）
  d3c4afb81 Merge pull request #428 from wusung/D-033-swe-20261889
  def3cdb26 Merge pull request #427 from wusung/D-032-swe-20261888
  d74651921 Merge pull request #433 from wusung/SA-103-swe-20261896
  cc2f88216 Merge pull request #429 from wusung/SA-090-swe-20261890
  ad6ab4dfb Merge pull request #425 from wusung/SA-008-swe-20261887
  dce687b48 Merge pull request #423 from wusung/SA-095-swe-20261885
  374e89a7c Merge pull request #421 from wusung/SA-101-swe-20261882
  bfcddcfaf Merge pull request #419 from wusung/SA-099-swe-20261880
  82fb43389 Merge pull request #417 from wusung/SA-212-swe-20261879
  c5ad76799 Merge pull request #416 from wusung/SA-095-swe-20261878
  f87baddf4 Merge pull request #415 from wusung/SA-090-swe-20261877
  3bb0abbe1 Merge pull request #414 from wusung/SA-095-swe-20261876
  9bfd1c2c5 Merge pull request #411 from wusung/SA-104-swe-20261820
  e685ccd67 Merge pull request #409 from wusung/SA-096-swe-20261866
  b4cfeded2 Merge pull request #396 from wusung/SA-113-swe-20261843
  ea688b711 Merge pull request #391 from wusung/SA-094-swe-20261577
  106ba9f35 Revert "Merge pull request #288 from wusung/D-023-swe-20261648"

- 本地驗證：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 與主線既有紅燈一致（oh-my-moda-agent --lib auth×3/loop_×1、--bin ommd auth_status×3），CI 仍為最終判定。
- 驗收條件：分支 tree 與 main 僅差 docs/notes/swe/D-060.md；PR 能與 main 乾淨合併（無衝突）；不合併、不移除 worktree、不直接執行 gh，推進器後續開 review tab 與 platform 合併。

**純文件：** 是

**已合入：** PR #540 148c4871b414d44509b8abfbd2fdcc4416097a86（pr_merge.py）
