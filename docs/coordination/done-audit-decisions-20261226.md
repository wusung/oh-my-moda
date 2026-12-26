# Done 稽核裁決（lead，2026-12-26）

依據：`/home/ubuntu/Workspace/oh-my-moda/docs/coordination/done-audit.md`（main `1872d25a9`）的 ❌ 欄，排除已有裁決的項目，未裁決者共 9 項。
核對方法：`git rev-list --count main..<分支>`（殘留分支獨有 commit 數）、`git merge-base --is-ancestor`（部署 `66aa1e4f3` 是否含該任務）、`docs/test-reports/` 是否存在。

## 裁決：全部 9 項維持 Done，不改回 In Progress

| ID | 不一致欄 | 核對結果（Bash 實際輸出） | 裁決理由 |
|---|---|---|---|
| D-264 | ②報告、④分支 | 報告 `docs/test-reports/D-264.md` 不存在；分支 `D-264-trial-swe-ommd` 獨有 commit 0 | 試跑（trial）任務，無獨立交付 commit；②為流程補件，交 platform 依測試報告流程補寫，不重開實作。 |
| D-266 | ②報告 | 報告 `docs/test-reports/D-266.md` 不存在；D-266 列於部署 `66aa1e4f3` 任務清單 | 實作已部署且 QA 通過（③⑤⑥⑦ 皆 ✅）；②為流程補件，交 platform 補寫，不重開實作。 |
| D-067 | ④分支 | `D-067-swe-20262163` 獨有 0；`D-067-swe-20262013` 獨有 11 | 已驗收、已部署；殘留分支為舊嘗試（swe-20262013 未合入），不影響 Done。清理交 platform，不由 lead 刪除有獨有 commit 的分支。 |
| D-077 | ④分支 | `D-077-swe-20262037` 獨有 12 | 驗收 PASS（PM `29ff740f9`），已部署；殘留為舊嘗試分支。清理交 platform，不由 lead 刪除。 |
| SA-048 | ⑥部署 | 實作 commit 所在任務列於部署 `66aa1e4f3` 任務清單；`deployed.json` hash `66aa1e4f3` 在 main 內 | 已部署。稽核 ⑥ 的判定與部署清單不一致，以部署清單為準。 |
| SA-088 | ④分支 | `SA-088-swe-20261518` 獨有 0 | 無獨有 commit，殘留分支可清理，交 platform。 |
| SA-100 | ④分支 | `SA-100-backport-v0.8.0` 獨有 2 | backport 屬已退役版本線（v0.8.0），已驗收、已部署；殘留交 platform 清理。 |
| SA-180 | ④分支 | `SA-180-swe-20261441` 獨有 11；`-20261533` 0；`-20261556` 獨有 2 | 已驗收、已部署；殘留為舊嘗試與 backport，交 platform 清理。 |
| SA-216 | ⑥部署 | 實作任務列於部署 `66aa1e4f3` 任務清單 | 已部署，與 SA-048 同理，以部署清單為準。 |

## 後續（不屬 lead 的操作，已交出）
1. **platform**：清理殘留分支。獨有 commit > 0 的分支（D-067-swe-20262013 11、D-077-swe-20262037 12、SA-100-backport-v0.8.0 2、SA-180-swe-20261441 11、SA-180-swe-20261556 2）先確認為舊嘗試或已退役版本線，再清理；lead 未刪。
2. **platform**：補寫測試報告 `docs/test-reports/D-264.md`、`docs/test-reports/D-266.md`（流程補件）。
3. **稽核判準**：⑥ 的 `deployed.json` 比對應改為「任務清單含於部署 commit」，避免與部署清單不一致（建議交 pump 維護者，lead 不改稽核腳本）。

## 結論
- 9 項：0 項改回 In Progress，9 項維持 Done（附上列理由）。
- 無新 swe 派工。
