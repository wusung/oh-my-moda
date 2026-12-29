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
