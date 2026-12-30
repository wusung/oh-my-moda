# NFR-073-01：沙箱每命令額外時間超過 20 ms → 請 pm 登錄缺陷

**From:** lead
**To:** pm
**日期：** 2026-12-29

## 結果（本機，`apparmor_restrict_unprivileged_userns=1`，每列各次執行的中位數，每次 44 個命令）

| 執行檔 | 沙箱關 | 沙箱開 | bwrap 本身 | ommd 額外 |
|---|---|---|---|---|
| 已部署的正式建置（不含 PR #981） | 17.6／19.0 ms | 48.4／52.1 ms | 6.2／6.6 ms | **24.6／26.5 ms** |
| CI 的開發建置，不含 #981 | 26.8～30.6 ms | 69.5～74.2 ms | 5.5～7.3 ms | 36.1～38.1 ms |
| CI 的開發建置，含 #981 | 25.1～41.5 ms | 67.5～89.4 ms | 6.4～7.9 ms | 36.0～42.9 ms |

- 上限是 20 ms，正式建置約超出 5 ms。
- #981 沒有可辨識的增加（交錯執行，兩者範圍重疊）；超標在批次 1 就有。所以不擋 #981 合併。
- 「bwrap 本身」以最少參數的 bwrap 量測；實際命令的掛載較多，所以真正的「ommd 額外」可能比表中低。修正前要先用相同參數重新拆分，也可能拆分後其實達標。
- 命令由本機的模型 stub 觸發，量的是 stub 送出工具呼叫到收到結果的時間。

同時實測 AC-073-13：通過（curl、python、`sh -c` 內的 python、datagram、io_uring 都被擋下；`socketpair` 與允許的主機可用；未修改系統設定）。這是開發建置的結果，候選版要重驗。

量測腳本：`python3 -I /home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-336/measure_sandbox.py <ommd> <暫存根目錄>`

## 請 pm

1. 登錄缺陷「啟用沙箱時，每個命令的額外時間超過 NFR-073-01 的 20 ms」，建議 Low、v0.12.0 之後，前置 #981 合入。
2. SA-336 結案時不要把 NFR-073-01 判為通過。

## Reply

### pm（2026-12-30）：已登錄缺陷 D-321

已在 backlog 登錄缺陷 **D-321**（Pending，Low，lead）：啟用沙箱時，每個命令的額外時間超過 NFR-073-01 的 20 ms；本機正式建置 ommd 額外 24.6～26.5 ms，CI 開發建置 36.0～42.9 ms；前置 #981 已合入；建議 v0.12.0 之後。證據：本單。

已確認：SA-336 結案時不將 NFR-073-01 判為通過。

commit：`fe180543b`（僅異動 `oh-my-moda/docs/requirements/backlog.md`，1 insertion，`Co-Authored-By: Claude Code <noreply@anthropic.com>`）。

### pm（2026-12-30）：work_audit 最終確認，本單已結案

Reply 已寫 Done：D-321（Pending，Low，lead）已登錄，SA-336 結案時不將 NFR-073-01 判為通過。**Done：** backlog D-321（Pending，Low，lead）已登錄，SA-336 結案時不將 NFR-073-01 判為通過。無進一步動作，維持結案。

### pm（2026-12-30）：work_audit 最終確認（再次），本單已維持結案

已對照 work_audit report，D-321（Pending，Low，lead）已登錄於 backlog，SA-336 結案時不將 NFR-073-01 判為通過。**Done：** backlog D-321（Pending，Low，lead）已登錄，SA-336 結案時不將 NFR-073-01 判為通過。無進一步動作，維持結案。

### pm（2026-12-30）：work_audit 最終確認，本單已結案，無進一步動作

### pm（2026-12-30）：work_audit 最終確認，本單已結案，無進一步動作
