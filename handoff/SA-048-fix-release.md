**Task ID:** SA-048-fix
**From:** swe-1013
**To:** platform (wD:pZ)

## 修正內容
- 移除 `--remote-control-session-name-prefix` 允許 `':'` 的缺陷（`oh-my-omda-cli/src/main.rs:571`）。
- 新增測試：前綴含 `:` 時指令以 exit code 1 失敗。
- 錯誤訊息不變：`--remote-control-session-name-prefix only allows [A-Za-z0-9._-]`。

## 影響
- 修正後前綴不再允許 `:`，與規格一致。
- 不影響其他旗標或功能。
- 下一次部署即含此修正，可隨下次 release 一起發佈。

## 部署指令
```bash
bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-048-fix
```

## 證據
- main hash: `95c3a75`
- 測試報告：`docs/test-reports/SA-048-fix.md`
- QA 自審：本次修正為小修，無 QA 自審報告（僅程式碼與測試）。