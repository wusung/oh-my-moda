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

### 裁決（2026-12-29，triage）

**判定：** PR #976（D-159）合入造成的 CI 新失敗，屬實作缺陷，需修正。

**根因：** `git log 1a7346443389..e020de5f27f4` 之間為 PR #976 合入（D-159）。D-159 改動 `agent.rs` 的 `handle_slash_command`（暫存 agent + `/output-style` 風格寫回本 session）與 `slash_commands.rs`，`/resume <會話 id>` 經此路徑分派，導致 `d311_resume_id::resume_by_id_switches_session` 由 base PASS 變為 FAIL。CI NEWFAIL 1，非偶發。

**證據：**
- `ci-result.sh`：build-test job 單一失敗 `d311_resume_id::resume_by_id_switches_session`；BASE run=52510944921 failed=0（合入前通過）。
- Merge commit e020de5f27f4：Merge PR #976 from wusung/D-159-swe-20262617，改動 agent.rs（17 行）、slash_commands.rs（35 行）等。

**行動：** 寫 `handoff/MAIN-CI-fail-e020de5f27f4-verify-fail.md`（**分類：** 實作缺陷），推進器 `main_broken.py fix-dispatch` 自動以 `swe-fix-start.sh` 從 origin/main 開 swe（原分支修），經 `task_pr.py open` 開 PR 合入 main。同時請 PM 登錄 defect（同步，不等 PM）。

**patrol.log：** 已記「PR #976（D-159）合入後 d311_resume_id::resume_by_id_switches_session CI 新失敗，派 swe 修正（MAIN-CI-fail-e020de5f27f4）」。

**不開 PR、不自行 revert、不自行改程式碼（triage §8.3 越權）。**
