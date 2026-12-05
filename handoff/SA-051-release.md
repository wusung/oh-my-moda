# Release: SA-051

**Task ID:** SA-051
**From:** swe-1001
**To:** platform
**Main Hash:** 3f95f45721987050f2d73c1c4da4f7625db4a239

## 變更摘要
`--safe-mode` 安全模式（REQ-051）：啟動時禁用所有自定義配置，提供乾淨、已知狀態的實例。

- `crates/oh-my-omda-config/src/settings.rs`：新增 `Settings::load_with_safe_mode(bool)`；safe mode 直接回傳 `Settings::default()`，完全不讀取 `OMD_SETTINGS_FILE`、`./omd.json|yaml|yml`、`./.claude/settings.*`、`~/.claude/settings.*`（含 keybindings / hooks / skills / permissions / model）。
- `crates/oh-my-omda-cli/src/main.rs`：新增 `--safe-mode` flag；啟動時 stderr 印出 `Safe mode: custom configuration (settings, keybindings, hooks, skills, plugins) is disabled; running with factory defaults.`；`--plugin-dir` / `--plugin-url` 在 safe mode 下被忽略並印提示（正常模式行為不變）。
- `docs/safe-mode.md`：記錄被禁用的項目與保留行為（NFR-051-02）。
- `crates/oh-my-omda-cli/tests/safe_mode.rs`：新增 6 個整合測試（AC-051-01/02/03/04 及對照組）。
- `docs/test-reports/SA-051.md`、`docs/qa/SA-051.md`：測試報告與 QA 自審（AC 全數 ✅；NFR-051-01 未做量化基準、`--safe-mode --version` 不印指示訊息等限制已在 QA 報告如實標記）。

`cargo test --workspace`：98 passed; 0 failed; 1 ignored（ignored 為既有 startup_test）。

## 測試與 QA 報告
- 測試報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-omda/docs/test-reports/SA-051.md`
- QA 自審報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-omda/docs/qa/SA-051.md`

## 部署指令
```bash
bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-051
```
