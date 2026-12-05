**Task ID:** SA-040
**From:** swe-1036
**To:** platform
**Date:** 2026-12-04

**main hash:** 8d074a9ce99aee104622b0e6b405585ca8f5801b（`SA-040: --from-pr 改為真實 PR→session 關聯查詢`；本次為 Redo，取代舊版 78e53cd 的硬編碼實作）

**部署結果（2026-12-04，platform 回報）:** ✅ DEPLOY PASS，實際部署 main 當下 HEAD `1b53b1c`（deploy commit `ce87b6a`，含 8d074a9；差異僅 SA 的 REQ-095/096/097 與 backlog docs commits，無 SA-040 程式碼變更）。`deployed.json`：`{"hash":"1b53b1c","tasks":"SA-040"}`；ommd sha256 `684b188fed3f7548`；platform 自驗 `cargo test --workspace` 197 passed / 0 failed（36 suites）；隔離 HOME 三項冒煙（未標記 exit 1／標記 exit 0／Restored session exit 0）全對。backlog 已標 SA-040 Deployed（commit `0e50a67`），PM 驗收待補。

**變更摘要:**
- `session.rs`：`SessionRecord` 新增 `#[serde(default)] pr: Option<String>`（舊檔相容）；新增 `normalize_pr`／`find_by_pr`／`set_pr`；新增 8 個單元測試。
- `main.rs`：**刪除** `lookup_session_by_pr` 與魔術值 `session_123`；`--from-pr` 改為真實查詢（normalize → find_by_pr → load_or_create）；新增 `--pr <PR>`（須搭配 `--session-id`，將 session 標記為該 PR）；錯誤路徑明確化（exit 1／2）。
- `tests/from_pr.rs`：新增 8 個整合測試。`cargo test --workspace`：36 × `test result: ok`，0 failed（於 main @ 8d074a9 實測）。

**報告路徑:**
- 測試報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/test-reports/SA-040.md
- QA 自審：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/qa/SA-040.md

**PM 驗收注意（重要，取代舊版一步驟驗法）：**
AC-040-01 的複驗**必須改為兩步驟流程**；舊版 `ommd --from-pr 123 --print test` 直接成功是硬編碼假行為，**不得**作為驗收依據。
1. 先標記：`ommd --session-id <uuid> --pr 123 --print x` → 預期 exit 0，stderr 含 `tagged with PR 123`
2. 再恢復：`ommd --from-pr 123 --print test` → 預期 exit 0，stdout 含 `Restored session: <uuid>` 與 `Print output: test`
- 未標記任何會話時 `--from-pr 123` **必須** exit 1（`Error: No session found for PR identifier: 123`）。
- AC-040-02（無效識別符 → exit 2；無會話 → exit 1）、AC-040-03（PR URL 與數字互相查詢）依交接單 SA-040-swe-1036 驗收一節與測試報告。

**部署指令:** `bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-040`

**部署後：** 請依部署腳本輸出回報（最後一行 `DEPLOY PASS <hash>` 或 `DEPLOY FAIL <原因>`），並一行通知 lead（wD:pT）。
