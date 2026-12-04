# SA-048-fix 測試報告

## 測試範圍
- 修正 `--remote-control-session-name-prefix` 允許 `':'` 的缺陷（移除 `|| c == ':'`）。
- 新增測試：前綴含 `:` 時指令應以 exit code 1 失敗。

## 測試指令
```bash
cd /home/ubuntu/Workspace/oh-my-moda-wt/SA048-fix-swe-1013/oh-my-omda
cargo test --workspace
```

## 測試結果
```
test result: ok. 131 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.89s
```

## 驗證項目
1. 現有測試全數通過（130 → 131）。
2. 新測試 `test_remote_control_session_name_prefix_rejects_colon` 通過。
3. 錯誤訊息一致：`--remote-control-session-name-prefix only allows [A-Za-z0-9._-]`。

## 影響
- 修正後前綴不再允許 `:`，與規格一致。
- 不影響其他旗標或功能。