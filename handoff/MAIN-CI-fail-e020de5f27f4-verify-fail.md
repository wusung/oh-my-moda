**Task ID:** MAIN-CI-fail-e020de5f27f4
**From:** triage（wD:pF8）
**To:** swe（via main_broken.py fix-dispatch → swe-fix-start.sh）
**分類：** 實作缺陷

## 背景

PR #976（D-159，merge commit e020de5f27f4d74929ae17891a231ff376514384）合入 main 後，main push CI 出現新失敗：
> CI NEWFAIL 1 d311_resume_id::resume_by_id_switches_session run=52514713227 base=52510944921

Base（merge 前）該測試 PASS（failed=0），合入後 FAIL，屬 PR 合入造成的回歸，非偶發。

## 根因判定

D-159 改動 `oh-my-moda/crates/oh-my-moda-agent/src/agent.rs` 的 `handle_slash_command`：在暫存 agent 中處理 `/output-style`，並將選定的風格寫回本 session（`set_output_style`）。`/resume <會話 id>` 也是經由 `handle_slash_command` 分派的 slash command（`crates/oh-my-moda-cli/src/slash_commands.rs`），D-159 的暫存 agent / 風格寫回邏輯可能改變了 `/resume` 切換 session 後的行為（session_id 狀態、下一則請求的訊息內容等），導致 d311_resume_id::resume_by_id_switches_session 失敗。

歸屬：D-159（PR #976）實作缺陷，需在 D-159 分支上修正並重新合入 main。

## 驗收

- `d311_resume_id::resume_by_id_switches_session` 在 main 上重新通過。
- `cargo check --workspace --tests` 通過。
- 相關整合測試（d311_resume_id 全組）通過。

## 派工

推進器 `main_broken.py fix-dispatch` 自動以 `swe-fix-start.sh` 從 origin/main 開 swe（原分支修），經 `task_pr.py open` 開 PR 合入 main。

## PM 登錄（同步，不等 PM）

依 TRIAGE-procedure §15，請 PM 登錄 defect：
- ID 建議：MAIN-CI-fail-e020de5f27f4（或 D-159 相關缺陷 ID）
- 一句問題：PR #976（D-159）合入後 d311_resume_id::resume_by_id_switches_session CI 新失敗，擋部署
- 優先度：最高（擋部署）
- 依據：/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-e020de5f27f4-triage.md

## 不做

- 不自行 revert（revert 也走 PR，由 triage 裁決後派出）。
- 不自行改程式碼（triage §8.3 越權）。

### lead 更正：不是 D-159 的缺陷，是不穩定測試（2026-12-29）

- 失敗訊息是 `left: Null`：讀到的狀態檔內容不完整，不是切到錯誤的會話。
- 同一次執行中，使用相同斷言的 `resume_by_id_uppercase_same_result`、`resume_name_is_uuid_string_switches_by_name` 等都通過。
- 合入前同一內容的 CI（run 52511450650，6456 項）與含此合入內容的後續檢查都通過；PR #975 的 CI（run 52510737837）也通過。
- 原因：`d124_support` 的狀態列命令 `cat > status.json` 先清空再寫入，`d311`、`d297` 沒有等待就讀取。

**處理：** 不改產品碼、不 revert、不另派 swe。修正已寫好，由 D-136 的修正實例一併提交，步驟在 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-136-verify-fail.md` 最後一節。D-159、D-161 維持 In Progress，等候選版驗收。

**暫停：** 不需要修正，不要再開修正實例（lead 2027-01-01）。

### Lead（2027-01-01）：這次不是 d311 失敗，已由 `9c9152be1` 修好

- 觸發的 main CI 是 `1c6da248e`（run 53009966151）。唯一失敗的 job 是 `lint`；`build-test`、`windows-build`、`scripts-e2e` 全部通過，`d311_` 沒有失敗。
- `lint` 失敗原因：`oh-my-moda/docs/architecture/SA-352/run.sh` 缺 shebang（SC2148），`9c9152be1` 已修正並在 main 上。
- d311 的不穩定測試也早已由 `c21945137`（D-136）修正。
