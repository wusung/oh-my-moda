**Task ID:** SA-076
**PR:** #235 https://github.com/wusung/oh-my-moda/pull/235
**分支：** SA-076-swe-20261540
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-076-swe-20261540
**Head：** dc1be3d0ab2ca32d1e7a1c6f2bd1daa25f73202d
**標題：** Redo acceptance 腳本 AC-019-01 補上 ok 分支（純文件任務）
**開立：** task_pr.py 2026-12-17 01:25:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-076
**分支:** SA-076-swe-20261540
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-076-swe-20261540
**交接單:** handoff/SA-076-swe-20261542.md
**main..HEAD:**
dc1be3d0 SA-076: 記錄 PR #235 merge-guard FAIL 退回原因並準備重推說明（純文件任務，crates/ 無程式碼改動）
e3546ddb SA-076: Redo acceptance 腳本 AC-019-01 兩分支皆 ng 導致無法 PASS，補上 ok 分支

## 本次修正與原因
PR #235 先前因 merge-guard FAIL 被擋（head e3546ddb）：退回檔 handoff/SA-076-verify-fail.md 註記「crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「純文件：是」」。上一輪 e3546ddb 已將 tests/acceptance/SA-076.sh AC-019-01 補上 ok 分支（兩分支皆 ng 1 導致無限 FAIL，改為補 ok 1），並追加 docs/notes/swe/SA-076.md 筆記；crates/ 無程式碼異動，屬純文件／測試任務。本輪僅補交接筆記（dc1be3d0）並重推 PR 說明，說明中已加「**純文件：是」**，不碰 crates/、不改程式碼。

**純文件：是**

## 驗收條件（SA-076 / REQ-019-json-schema）
- AC-019-01：`ommd --json-schema schema.json --print "test"`，正確 schema 下正常執行並退出碼 0；不再出現 `unexpected argument '--json-schema'`。
- AC-019-02：`ommd --json-schema schema-bad.json --print "test"`，回報 `Error: input does not match JSON schema`，退出碼非零。

## 本機驗證（worktree 內 target/debug/ommd）
- `cargo check --workspace --tests`：通過（僅既有警告）。
- `cargo test --workspace --no-fail-fast`：全部通過（全工作區無失敗）。
- acceptance 腳本：AC-019-01 PASS（exit 0）、AC-019-02 PASS（`{"error":"Error: input does not match JSON schema}`、exit 1），整體 EXIT 0。

**已合入：** PR #235 9fa6b1ebdd937fdefd3effdad4974e4a9d5dde9a（pr_merge.py）
