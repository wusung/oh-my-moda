**Task ID:** SA-336
**PR:** #958 https://github.com/wusung/oh-my-moda/pull/958
**分支：** SA-336-swe-20262585
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-336-swe-20262585
**Head：** 1d946734b1788bf08f1b16ba2b18f1202b657938
**標題：** SA-336: 沙箱網路隔離（批次 1）— 網路命名空間、proxy、seccomp、工具結果說明
**開立：** task_pr.py 2026-12-29 10:43:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-336 沙箱網路隔離（批次 1）。

## 內容

- bwrap `--unshare-net`；沙箱內的啟動程式（ommd 以標記參數執行）建立本機 listener，經 `SCM_RIGHTS` 傳回 ommd；ommd 在沙箱外 `accept`，依規則判斷每個連線。啟動程式在傳回 listener 前關閉 C 以外的所有 fd（`close_range`）。
- socket 過濾以 bwrap `--seccomp` 套用（手寫 BPF，x86_64、aarch64 及其 32 位元相容程式）：`AF_UNIX`／`AF_VSOCK` 的 `socket`、`io_uring`、x32、i386 `socketcall` 回 `EPERM`；其他架構不套用並警告一次。
- proxy（`sandbox/net/`）：CONNECT 與 absolute-form；一連線一請求；名稱只接受 LDH；長度 ≤ 253；標頭控制字元回 400；回送位址檢查（`::ffff:` 先 canonical）；上游 proxy（帳密以 `Proxy-Authorization`，`ommd sandbox` 與錯誤訊息不顯示帳密）。
- 判斷順序：deniedDomains → allowedDomains → strictAllowlist／allowManagedDomainsOnly → bypassPermissions 放行 → 其餘拒絕。
- 工具結果說明：被擋的主機、原因、設定鍵與依原因的建議（不建議放寬權限）。
- 移除命令文字的網路檢查與 `socat` 檢查（pm 裁決）；`ommd sandbox` 顯示新的網路設定。
- 文件：`docs/usage.md` 沙箱一節（網路、Unix socket、32 位元限制、不需要 socat）；筆記 `docs/notes/swe/SA-336.md`。
- 合併 main（SA-353，`708e7d57b`）：獨立 merge commit（`c2b306b96`）；sa353 測試的 socat 條件移除獨立一個 commit（`41f79cb16`）。

## 測試（GitHub，HEAD `41f79cb16` 合併後；SKIPPED 皆為 0）

| 組別 | run | 通過 |
|---|---|---|
| `oh-my-moda-cli sa336_` | 52429308965 | 13（1 ignored：overhead 量測） |
| `oh-my-moda-cli sa093_` | 52429073154 | 25 |
| `oh-my-moda-cli sa353_` | 52428842631 | 18 |
| `oh-my-moda-cli sandbox` | 52429950987 | 109（1 ignored） |
| `oh-my-moda-agent --lib sandbox` | 52429504258 | 190 |
| `oh-my-moda-agent --lib placeholder` | 52429766496 | 11 |
| `oh-my-moda-cli d141_` | 52434865081 | 10 |
| `oh-my-moda-cli d196_` | 52435087888 | 49 |
| `oh-my-moda-cli d226_` | 52433018758 | 28 |
| `oh-my-moda-cli d187_` | 52433226744 | 26 |
| `oh-my-moda-cli d235_` | 52433457318 | 28 |
| `oh-my-moda-cli d256_` | 52433701567 | 30（1 ignored） |
| `oh-my-moda-cli d258_` | 52433973325 | 20 |
| `oh-my-moda-cli sa191_` | 52434192927 | 11 |
| `oh-my-moda-cli sa317_` | 52434411315 | 12 |
| `oh-my-moda-cli sa340_` | 52434638918 | 29 |

`oh-my-moda-config --lib sandbox`：42 通過（run 52425998328，合併前；合併只帶來 agent 與 cli 的改動）。

## 已知限制（寫進 usage.md）

- 不支援 SOCKS（git over ssh 不能用）；上游 proxy 時只做名稱規則。
- i386 `socketcall` 整個擋下，32 位元程式的 `socketpair` 也可能失敗。
- plan 模式的命令仍會執行（既有缺陷，另立 handoff/PLAN-mode-run-path-pm.md；本 PR 不修）。

**暫緩合併：** lead 要以 PR 的 CI 執行檔量測 NFR-073-01 與實測 AC-073-13，確認後由 lead 移除本行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
