**Task ID:** SA-076
**PR:** #332 https://github.com/wusung/oh-my-moda/pull/332
**分支：** SA-076-swe-20261725
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-076-swe-20261725
**Head：** 0752ef5d1f43523f0c1391935e42f0462e5c9a5e
**標題：** SA-076 Redo 驗收重驗記錄，--json-schema 程式碼已完整合入 main
**開立：** task_pr.py 2026-12-18 20:33:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-076
**分支:** SA-076-swe-20261725
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-076-swe-20261725
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-076-swe-20261725.md
**main..HEAD:**
0752ef5d1 SA-076: Redo 驗收重驗記錄，--json-schema 程式碼已完整合入 main

## 本次修正與原因
本輪僅補交接筆記，不碰 crates/、不改程式碼。SA-076 `--json-schema` 程式碼已完整合入 main（PR #206 / #231 / #235），此 worktree 位於 main HEAD，工作樹乾淨。
- docs/notes/swe/SA-076.md：補 `## 2026-12-18 swe-20261725 Redo` 節，記錄本機驗證結果（cargo check --workspace --tests：0 error；cargo test --workspace --no-fail-fast：全工作區 0 failed；json_schema 單元測試 7 passed；tests/acceptance/SA-076.sh 以 target/debug/ommd 執行：PASS 1 exit 0、PASS 2 `{"error":"Error: input does not match JSON schema}` exit 1，整體 exit 0），並說明 docs/acceptance/SA-076.md 顯示 FAIL 係因 qa 用舊部署 bin `ommd @ 78bf1e5c`（predates `--json-schema`）實測，回報 `unexpected argument '--json-schema'`（exit 2）；非程式缺陷，source 與本機組建均正確。

## 驗收條件（SA-076 / REQ-019-json-schema）
- AC-019-01：`ommd --json-schema schema.json --print "test"`，正確 schema 下正常執行並退出碼 0；不再出現 `unexpected argument '--json-schema'`。
- AC-019-02：`ommd --json-schema schema-bad.json --print "test"`，回報 `Error: input does not match JSON schema`，退出碼非零。

**純文件：是**

**已合入：** PR #332 b1f3b3d46c4b513b6895c90e4e8646f8c767d817（pr_merge.py）

**已合入：** PR #332 b1f3b3d46c4b513b6895c90e4e8646f8c767d817（pr_merge.py）
