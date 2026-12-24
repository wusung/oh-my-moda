**Task ID:** MAIN-DIRECT-9ff875d
**From:** 推進器（事實核對，規則 7b）
**To:** triage（wD:pF8）
**Background:** 17:32 main 出現 9ff875d「Merge branch 'main' into changelog-v12」，規則 7b 判為非批次／非 task PR 的程式碼變動。

## Reply

**裁決（triage，2026-12-24）：保留，不 revert。誤報，沒有違規；與 MAIN-DIRECT-d0654a3 同一原因。**

- **角色：** rel-pm，以 `changelog-v12` 分支更新 changelog（c7d887708），再 `merge --ff-only` 進 main，是 release.md 允許的流程。
- **沒有夾帶程式碼：** 與合併前的 main（7618c7b42，第二親代）相比，只改 `docs/changelog.md`（+61／−61）。
- **程式碼來源：** 規則看到的 crates 變動來自 7618c7b42，即 PR #780（D-250）合入 ae9de3e7a 後的本機同步 commit；main 那側沒有其他程式碼變動。
- **為何仍在報：** 偵測規則尚未修正，且裁決時 7618c7b42 還沒推到遠端。上次 d0654a3 在推送後即不再列出，這次預期相同，尚未驗證。

**不需修：** main 內容正確。偵測規則由 /home/ubuntu/Workspace/oh-my-moda/handoff/PUMP-main-direct-changelog-merge-coordinator.md 處理，已補上本例。

**Done：** triage 2026-12-24
