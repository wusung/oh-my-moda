**Task ID:** SA-349
**PR:** #1012 https://github.com/wusung/oh-my-moda/pull/1012
**分支：** SA-349-swe-20262660
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-349-swe-20262660
**Head：** afd0c85f9597e61d5152d1c9712a2ed8ecdbf4e6
**標題：** 指示檔支援 @路徑 匯入其他檔案
**開立：** task_pr.py 2026-12-30 05:23:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-349，REQ-312）

`AGENTS.md` 等指示檔中的 `@路徑` 會把該檔案的內容一併送給模型，寫法與 Claude Code 相同。以前模型只看到一行路徑，也沒有警告。

- 適用五層指示檔，以及 `--bare --add-dir` 目錄的指示檔。相對路徑以寫著它的檔案所在目錄為準；最多四層，同一個檔案只載入一次。
- 以 Markdown 語法樹判定，程式碼、HTML 註解與連結網址中的 `@` 不算。
- 指示檔原文不變；被匯入的檔案緊接在後，以自己的路徑標記。
- `Read` 的 deny 規則照常適用，含指向該檔的符號連結；權限設定損毀時不匯入。
- 專案層與 local 層只能匯入專案內的檔案。其他位置要列在使用者層或 managed 的新設定鍵 `trustedExternalRules`；網路路徑一律不載入。
- 專案外未核准、沒有讀取權限、超過 4 MiB 時，stderr 各印一行警告，不含檔案內容。

## 行為變更（需列入 v0.12.0 changelog）

- 既有指示檔中符合寫法的 `@路徑` 會開始帶入檔案內容，token 用量因此增加。
- `/context` 的記憶檔用量改為全部載入的指示檔與匯入的檔案；以前只算目前目錄的 `AGENTS.md`。`/context all` 逐一列出。

說明在 `docs/usage.md`「用 `@路徑` 匯入其他檔案」。

## 不在本次

規則檔的匯入（AC-312-07）由 SA-182 處理；`/code-review` 的審查代理與子目錄的 `AGENTS.md` 不展開匯入。

## 測試（GitHub Actions）

- config 單元測試：`trusted_rules`
- agent 單元測試：`claude_md`、`context_command`、`agent::`
- cli 整合測試：`sa349_`、`claudemd_injection`、`sa334_`、`d015_`、`d169_`、`d320_`、`sa381_`、`sa329_`、`sa347_`、`d124_`、`d316_`、`d174_`

第一輪（`31144d699`）只有 `sa349_` 有 1 項失敗：`--bare` 仍為沒有載入的指示檔印匯入警告，其餘全過。`afd0c85f9` 修正後重跑 `agent::`、`claude_md`、`sa349_`、`claudemd_injection`、`d015_`、`sa334_`、`d092_`，全部通過；其他組沒有在修正後單獨重跑，由本 PR 的完整 CI 涵蓋。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1012 bcf2446c59160c04262f04f0eaed0310e6fd89a9（pr_merge.py）
