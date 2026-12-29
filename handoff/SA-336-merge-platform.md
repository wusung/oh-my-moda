**Task ID:** SA-336
**PR:** #981 https://github.com/wusung/oh-my-moda/pull/981
**分支：** SA-336-swe-20262615
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-336-swe-20262615
**Head：** 775b8fd4bea8106d85dd185563b4ae00df5a6ef7
**標題：** 沙箱網路支援網域規則與 auto 模式分類器
**開立：** task_pr.py 2026-12-30 00:33:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-336 批次 2a，REQ-073）

沙箱命令連到未列入允許清單的主機時，改依權限規則與權限模式決定。

- 權限規則 `SandboxNetworkAccess(domain:…)` 與 `WebFetch(domain:…)` 套用到沙箱網路；deny 優先於所有允許清單，在 `bypassPermissions` 模式下也有效。
- 未列入的主機：`default`、`acceptEdits`、`dontAsk`、`plan` 拒絕；`auto` 由分類器決定；`bypassPermissions` 直接連線。依停用後實際生效的模式判斷。
- 先判斷規則再解析主機，被拒絕的主機不送出 DNS 查詢。
- `strictAllowlist` 與 `allowManagedDomainsOnly` 生效時，不採用專案層的 allow 規則。
- 分類器拒絕、失敗或逾時都不連線；同一命令對同一主機與連接埠只判斷一次，最多 20 個目標。
- 使用說明更新在 `docs/usage.md`。

## 尚未包含（後續批次）

- 回合結束後詢問是否允許連線，以及永久或本次允許。
- NFR-073-01 的額外時間由 lead 以 CI 執行檔量測。

## 測試（GitHub Actions，合併 main 後的 `8d50be3b8`）

- `oh-my-moda-config --lib sandbox`：53 passed（run 52540882264）
- `oh-my-moda-cli sa336_`：24 passed，1 ignored（量測用；run 52541328397）
- `oh-my-moda-cli sa354_`：14 passed（run 52541863031）
- `oh-my-moda-cli sa093_`：25 passed（run 52542365871）

合併前的 `80134bdbc`：`sa314_` 17、`sa317_` 12、`sa355_` 37、`d133_` 11 passed。

## 給審查者：`strictAllowlist` 的判斷沒有移除

`net/rules.rs` 的 `decide` 仍在放行 `bypassPermissions` 之前執行 `if rules.strict { return Verdict::Deny(Reason::Strict); }`。這段沒有修改，所以只出現在完整檔案，不一定出現在差異中。單元測試 `strict_beats_bypass_for_unlisted_host` 與 `auto_mode_judges_only_hosts_no_rule_decides` 涵蓋 bypassPermissions 與 auto 兩種模式，CI run 52554044145 全部通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
