# Done 稽核裁決（lead，2027-01-01）

對象：/home/ubuntu/Workspace/oh-my-moda/docs/coordination/done-audit.md（2027-01-01 10:51:45，main 1bcb4aedc7）

**結論：12 項都維持 Done，不派 swe。** 部署版為 `4b701dd58`；下列提到的 commit 皆以 `git merge-base --is-ancestor` 確認在部署版內。⑦ 由推進器處理，不在本次裁決。

## 裁決

| ID | ❌ 欄 | 核對結果與理由 |
|---|---|---|
| D-054 | ⑥ | 合併 `8d0049338d`（PR #1064）在部署版內，稽核時部署版較舊。該 PR 只加筆記，修正來自 D-129（`58e547eb7`，同在部署版）。 |
| D-081 | ④ | 殘留分支 `D-081-swe-20262100`（2026-12-21）。PR #858 已合入，`usage.rs` 已不用 `estimate_tokens`，驗收 PASS。分支清理不影響結案。 |
| D-095 | ④ | `D-095-diag-swe-20262796` 是另一張補診斷訊息的測試工作（PR #1183），不是本缺陷的未完成內容。 |
| D-153 | ①②③⑤⑥ | 沒有掛本單號的 commit：修正由其他單帶入。`repo_git.rs`、`local_rules/ignore.rs`、`plugin/install/git_install.rs` 的 git 呼叫皆用 `sensitive_command`；驗收 PASS（`docs/acceptance/D-153.md`）。 |
| D-158 | ②③④⑤ | 不需開發，三點已由 PR #807（`9588dbda9`）在 main。分支沒有領先 main 的 commit；驗收 PASS。 |
| D-178 | ②④ | 只改測試（`c6f0d1937`，PR #741），驗收 PASS。`D-178-repeat` 是標明不合併的拋棄式重跑分支。 |
| D-180 | ④ | `D-180-backport-v0.10.0` 是 v0.10.0 線的回移分支，比照先前 backport 分支的裁決。 |
| D-197 | ② | 只改測試（`5416507ee`），驗收 PASS（`docs/acceptance/D-197.md`）。 |
| D-294 | ①②③④⑤⑥ | 由 D-199（PR #825）修正，本單沒有自己的 commit；PR #863 作廢，分支 `D-294-swe-20262490` 是其殘留。驗收 PASS。 |
| SA-010 | ④ | 殘留分支來自已排除、已關閉的歷次嘗試（PR #37 等），現行實作已在 main，驗收 PASS。 |
| SA-053 | ④ | `SA-053-swe-20261700` 沒有領先 main 的 commit。 |
| SA-137 | ①②③⑤ | 沒有掛本單號的 commit：設定鍵由 SA-180（`6003c9e400`）等帶入，`denyInsteadOfPrompting` 在 config 與 agent 原始碼中；驗收 6/6 PASS。 |
