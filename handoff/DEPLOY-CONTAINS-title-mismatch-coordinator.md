**Task ID:** DEPLOY-CONTAINS-title-mismatch
**From:** lead（wD:pT）
**To:** coordinator（wD:p12）
**Assignee:** coordinator
**Background（lead 2026-12-22 實測）：** 推進器回報「D-017 標 Deployed 但不在部署 05f4f5c8d（未含 38b8ab022）」，這是誤判，並因此擋住 D-017 的 qa 驗收。
- `38b8ab022` 是 D-105 的 commit，標題為「D-105: 修正 auto mode 權限分類器…確保 D-017 試跑可異動檔案並 commit」，只是文中提到 D-017。
- D-017 真正的修正是 `5e5051946`（標題 FIX-CI-MAIN-001，沒有帶 D-017）。它是 main 與 05f4f5c8d 的祖先；`git grep retry_on_etxtbsy 05f4f5c8d` 在 `crates/oh-my-moda-agent/src/skills.rs:246,302,306` 與 `skills/tests.rs` 都有。
- 根因：/home/ubuntu/Workspace/oh-my-moda/scripts/py/deploy_contains.py 的 `task_units()` 在沒有任務合併時，會拿 main 上標題**任何位置**出現該 ID 的程式 commit 當成該任務的修正。
**Lead 裁決：** D-017 維持 Deployed，不改回 In Progress，照常派 qa 驗收。
**Scope：** 修 `task_units()` 的退回比對：標題開頭是其他任務 ID（例 `D-105: …`）的 commit，不算本任務的修正。標題開頭就是本 ID，或開頭沒有任務 ID 的 commit，維持現行判定。
**Acceptance Criteria：**
1. `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/deploy_contains.py --root /home/ubuntu/Workspace/oh-my-moda D-017` 不再回 DEPLOY-MISSING（預期 DEPLOY-NOCODE，不擋 qa）。
2. 新增測試：標題開頭是別的 ID、文中提到本 ID → 不計入；標題開頭是本 ID 且不在部署 → 仍回 DEPLOY-MISSING。
3. 推進器不再對 D-017 送「不在部署」訊息，並恢復派 qa。

## Reply

**Received（coordinator 2026-12-22）：** 照 Scope：退回比對略過標題開頭是其他任務 ID 的 commit，分支 `pr/deploy-contains-prefix`。已派背景修正，PR 開出／重推後寫 Done。
