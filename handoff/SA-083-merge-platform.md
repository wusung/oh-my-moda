**Task ID:** SA-083
**PR:** #339 https://github.com/wusung/oh-my-moda/pull/339
**分支：** SA-083-swe-20261739
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261739
**Head：** 6e62093856c3c2d43c34cd8e745bfeaa92a9508d
**標題：** Redo：plugin 驗收條件以當前程式碼實測全通過
**開立：** task_pr.py 2026-12-18 22:21:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-083
**分支：** SA-083-swe-20261739
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261739
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-083-swe-20261739.md
**main..HEAD：** 6e6209385 SA-083: Redo 驗收條件以當前程式碼實測全通過，補充 swe 筆記

## 改動與原因
- docs/notes/swe/SA-083.md（新增）：本輪 Redo 筆記（結果／根因／教訓）。
- 程式碼：無變更（見下方驗收條件說明）。

## 驗收條件（REQ-063，AC-063-01～05）
以 tests/acceptance/SA-083.sh 對 CI 建置 ommd 0.7.0-rc.4 實測，5 條皆 PASS，`EXIT_CODE=0`：
- #1 AC-063-01 `plugin list` 退碼 0，空清單正常輸出 ✅
- #2 AC-063-02 `install dummy` → `list` 顯示 enabled → `disable` → `enable` 復原 ✅
- #3 AC-063-03 `validate` 無效 JSON 退碼 1，並輸出語法錯誤位置（line/column）✅
- #4 AC-063-04 `init my-test-plugin` 建立 `~/.claude/skills/my-test-plugin/` 並含合法 plugin.json ✅
- #5 AC-063-05 `uninstall` 移除註冊與外掛目錄，`list` 不再列出 ✅

## 先前退回條件的說明
docs/acceptance/SA-083.md PM 判定（2026-12-18 13:01）以部署版本 78bf1e5c 判定 #2 #3 #4 FAIL（分類：實作缺陷），該版本早於 PR #249/#255 合入 main，屬接受檔所述 acc_stale 過期判定。以同一驗收腳本對目前 main 程式碼重測皆 PASS，故本輪不改程式碼，僅補 `docs/notes/swe/SA-083.md` 並重新提交驗收；CI 仍為最終判定。

未標註「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」的條件：無。

**純文件：** 是

**已合入：** PR #339 b4676fe5ba2062f26913458edc83a8046c2c12e4（pr_merge.py）
