**Task ID:** SA-060-swe-ommd-regex-defect
**PR:** #99 https://github.com/wusung/oh-my-moda/pull/99
**分支：** SA-060-swe-ommd-regex-defect-swe-20261288
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-regex-defect-swe-20261288
**Head：** 700b49c59e7a796a3626539bb99945ffbe665d2f
**標題：** SA-060-swe-ommd-regex-defect: 修正 ommd 內部 grep 正則表達式錯誤
**開立：** task_pr.py 2026-12-13 12:50:43（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-060-swe-ommd-regex-defect
**分支:** SA-060-swe-ommd-regex-defect-swe-20261288
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-regex-defect-swe-20261288/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-060-swe-ommd-regex-defect-swe-20261288.md

**git log --oneline main..HEAD:**
700b49c5 SA-060-swe-ommd-regex-defect: 修正 ommd 內部 grep 正則表達式錯誤（Ultrareview counted repetition 未閉合）

**改了哪些檔與原因:**
- crates/oh-my-moda-agent/src/tool/grep.rs
  - 新增 escape_literal_braces()，將 pattern 中「非合法計數重複（{n}/{n,}/{n,m}）以外的 '{' / '}'」轉義為 literal，
    使 'Ultrareview {...}' 這類 pattern 不再拋出 'regex parse error: unclosed counted repetition'。
  - 合法的 {n}、{n,}、{n,m} 保持不變，不改變對外 regex 行為；僅修正內部解析缺陷，不改對外 CLI 行為。
  - 單一檔、57 行插入 / 2 行刪除，未超過模組化上限（.rs ≤ 800 行、單一函式 ≤ 100 行），未加內建測試區塊。

**驗收條件:**
- 程式碼已修改並 commit（訊息含 Task ID SA-060-swe-ommd-regex-defect，SHA 700b49c5）。
- 以 task_pr.py 開 task PR，寫 PR 紀錄 handoff/SA-060-swe-ommd-regex-defect-merge-platform.md。
- 未在本機編譯（build／test 由 GitHub Actions 判定）；不合併、不寫測試報告／QA、不移除 worktree。

**已合入：** PR #99 c2c0b4b35a3d4ac7618dabec1654f0d977da2ba6（pr_merge.py）
