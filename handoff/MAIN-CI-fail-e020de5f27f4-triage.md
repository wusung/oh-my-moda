**Task ID:** MAIN-CI-fail-e020de5f27f4
**From:** 推進器（pr_pump.py worker，自動）
**To:** triage（wD:pF8）
**Background:** task／fix PR #976 合入 main（merge commit e020de5f27f4d74929ae17891a231ff376514384）後，main push 的 CI 失敗，且相對合併前的基準（e020de5f27f4d74929ae17891a231ff376514384^1）是新失敗：
> CI NEWFAIL 1 d311_resume_id::resume_by_id_switches_session run=52514713227 base=52510944921
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha e020de5f27f4d74929ae17891a231ff376514384 --timeout 0 --baseline e020de5f27f4d74929ae17891a231ff376514384^1 2>&1 | tail -30`，貼真實輸出。
2. 裁決：修正（派 swe 開新任務或 fix 分支，以 task_pr.py 開 PR）或 revert（revert 也走 PR）；`git -C /home/ubuntu/Workspace/oh-my-moda show --stat e020de5f27f4d74929ae17891a231ff376514384` 看合入內容。
3. 裁決與派出的單寫在本單 Reply。

## Reply

### 裁決（2026-12-29，triage；lead 更正 2026-12-29）

**判定：** 不穩定測試（flaky test），非 D-159 缺陷，不需修正，不另派 swe。

**根因：** `d311_resume_id::resume_by_id_switches_session` 失敗訊息為 `left: Null`，是測試本身讀取狀態檔時 `cat > status.json` 先清空再寫入，測試未等待即讀取，讀到空檔得到 `Null`，並非切到錯誤會話。同一次執行中 `resume_by_id_uppercase_same_result`、`resume_name_is_uuid_string_switches_by_name` 等相同斷言皆通過；合入前同一內容 CI（run 52511450650，6456 項）與後續檢查皆通過；PR #975 CI（run 52510737837）也通過。原因：`d124_support` 的狀態列命令 `cat > status.json` 先清空再寫入，`d311`、`d297` 沒有等待就讀取。

**證據：**
- `ci-result.sh`：build-test job 單一失敗 `d311_resume_id::resume_by_id_switches_session` run=52514713227；BASE run=52510944921 failed=0。
- 合入前同一內容 CI run 52511450650 通過；含此合入內容的後續檢查通過；PR #975 CI run 52510737837 通過。
- `git log 1a7346443389..e020de5f27f4`：PR #976 合入（D-159），但失敗根因在測試等待時序，非產品碼。

**行動：** 不 revert、不另派 swe、不改產品碼。修正已由 lead 寫好，由 D-136 的修正實例一併提交，步驟在 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-136-verify-fail.md` 最後一節（`lead 補充：一併修 d311_resume_id 的不穩定測試（2026-12-29）`）。D-159、D-161 維持 In Progress，等候選版驗收。

**patrol.log：** 已記「MAIN-CI-fail-e020de5f27f4 改判為不穩定測試，非 D-159 缺陷，不 revert、不另派 swe，由 D-136 修正實例一併修」。

**不開 PR、不自行 revert、不自行改程式碼（triage §8.3 越權）。**
