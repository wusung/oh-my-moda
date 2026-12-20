**Task ID:** SA-221
**PR:** #462 https://github.com/wusung/oh-my-moda/pull/462
**分支：** SA-221-swe-20261920
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920
**Head：** 856a1d0080070be6e500042eae254e801ba8eeee
**標題：** Redo 請求路徑依優先序讀憑證庫＋憑證庫改 ~/.ommd/.credentials.json＋/login /logout
**開立：** task_pr.py 2026-12-20 10:34:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-221（Redo：rc.6 驗收 FAIL #2 #3 #4 #5 #9，PM 判定 2026-12-20 08:40）
**分支：** SA-221-swe-20261920
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-swe-20261920.md
**驗收檔：** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-221.md（以最後的 PM 判定段為正本）

```
856a1d008 SA-221: merge main，解 anthropic.rs／module-baseline.json 與 D-048 衝突
db3283953 SA-221: Redo 模型請求路徑依 FR-221-08 讀憑證庫、憑證庫改 ~/.ommd/.credentials.json、/login /logout
```

## 本輪（swe-20261943，2026-12-20）：解 main 衝突
- 退回原因：PR #462（head db3283953）與 main 衝突（handoff/SA-221-verify-fail.md 最後一段）。
- `git merge main`（00578fcef，未 rebase）。衝突：
  - `oh-my-moda-model/src/anthropic.rs`：保留 SA-221 的 `with_key_resolver`／`missing_key_error` 與 D-048 的 `with_default_max_tokens`／`with_retry_policy`；`generate_with_events` 無金鑰錯誤改用 `missing_key_error()`（AC-221-02 提示 `ommd auth login`），移除 D-048 已不需要的 `StreamExt` import。
  - `scripts/module-baseline.json`：依 main 刪除 `generate_with_events` 基準（D-048 已降到上限內）。
- 本輪無其他行為改動。
- 本機：`cargo check --workspace --tests` Finished 0 error；`cargo test --workspace --no-fail-fast` EXIT=0，105 suites，1508 passed / 0 failed；`module_lint.py` MODULE-LINT OK。

## 根因
`resolve_auth_source` 只在 `auth status` 呼叫；請求路徑 `Settings::model_api_key()` 只看 `model.api_key`＋env，兩邊的優先序不同，所以登入後 `-p` 仍然回 no API key，status 回報的 source 也和實際送出的金鑰不一致。

## 逐條修正（對應 PM Redo 範圍 1～7／lead 補充 (1)～(7)）
1. **請求路徑依優先序取金鑰**：新增 `oh_my_moda_config::credentials::resolve_with`（設定檔 `providers.<id>.apiKey`，相容 `model.api_key` > 憑證庫，OAuth／Device 先於 ApiKey > `OMMD_AUTH_TOKEN`／`OMMD_API_KEY`／`MODA_API_KEY`）。`Settings::model_api_key()` 與 `auth::resolve_auth_source` 都走它 → **status 的 source 就是實際送出金鑰的來源**（AC-221-03／04／05）。Settings 新增 `providers` 區段。
2. **憑證庫路徑**：改為 `~/.ommd/.credentials.json`（0600，目錄 0700）。`AuthManager::new` 會先把舊 `~/.moda/auth.json` 遷移過去（原子寫入後刪舊檔）；尚未遷移時，請求路徑也會讀舊檔。
3. **同一 session 立即生效**：`AnthropicModel::with_key_resolver`，`build_model` 每次請求重新解析（設定檔 > 憑證庫 > env > setup-token），所以登入／登出馬上生效。
4. **無金鑰錯誤**：改為 `run \`ommd auth login\` (or /login in interactive mode), or set OMMD_AUTH_TOKEN or OMMD_API_KEY`（保留 AC-184-05 要求的 OMMD_* 名稱）。三處重複的錯誤合併成 `missing_key_error()`。
5. **`activeProvider`**：回傳 provider id（`moda`），不再回傳模型名；`loggedIn` 改由實際來源判定，消除「loggedIn:true 但 method／source 為 none」的矛盾。
6. **TTY `auth login`**：在 stderr 顯示不回顯提示「貼上 moda 的 API 金鑰（輸入不會顯示，Enter 送出，Ctrl-C 取消）：」（FR-221-02）。
7. **互動 `/login`、`/logout`**：`agent/src/slash_commands/login.rs`、`logout.rs`（一個命令一個檔，在 `slash_commands.rs` 清單登記，並加入 `/help`）。`/login` 列出 provider（Enter 預設 moda），以不回顯方式讀金鑰並寫入憑證庫；`/logout [provider]` 冪等。

## 測試（不讀真實金鑰檔）
- `config/src/credentials/tests.rs`：優先序、其他 provider 忽略、OAuth 先於 ApiKey、Debug 不露值。
- `agent/src/auth/tests.rs`：`providers.moda.apiKey` 的 source 為 `config:`、activeProvider=moda、舊檔遷移後 0600／0700。
- `cli/tests/sa221_auth_request_path.rs`：127.0.0.1 stub 只接受隨機 K，逐請求記錄送出的金鑰是否 ==K。涵蓋：登入後 `-p` 成功（AC-03）、憑證庫優先於 env 且 status 一致（AC-04a）、`providers.moda.apiKey` 優先且 source 為 `config:`（AC-04b）、無效→有效再登入→登出（AC-05／06）、無金鑰提示 auth login（AC-02）、舊檔讀取與遷移。全部 6/6 通過。
- 互動 pty 實測（stub＋隨機 K）：`/login`→Enter→貼 K→送出得 STUB-OK（stub 記錄 [K]）；`/logout`→送出顯示 `no API key … run \`ommd auth login\``，stub 0 請求；輸出不含 K。
- TTY `auth login` pty 實測：提示出現；Ctrl-C 後 SIGINT 結束，未建立憑證檔。

## 本機驗證
- `cargo check --workspace --tests`：Finished，0 error
- `cargo test --workspace --no-fail-fast -- --test-threads=1`：EXIT=0，96 suites，**1447 passed / 0 failed**
- 未序列化的全套測試：失敗只出現在既有的偶發測試，每輪不同：`d018_input_echo`（PTY 20s 逾時，見 docs/test-reports/D-018.md）、`commands::plugin::install::tests::*`（mcp 測試切換行程 cwd 時與 plugin install 測試 spawn 的 `sh` 競爭；只跑 `commands::mcp`＋`commands::plugin::install` 即可重現，本 diff 兩者都沒碰；SA-251 筆記也記錄過）。單獨跑都通過。
- `scripts/py/module_lint.py`：MODULE-LINT OK；基準下修 settings.rs 1520→1514、`generate_with_events` 187→182。

## 驗收條件
下一輪 qa 重驗 AC-221-01～09 全部 9 條，包含 #6 logout。

## 未做
無。退回檔沒有「屬其他任務」的條件。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
