# 互動模式說明（ommd）

本文描述 `ommd` 互動模式（`ommd` 不帶 `--print` 時）的終端渲染行為：角色標記、回顯、顏色、預打輸入與控制字元。

## 角色標記（SA-154 / FR-154-01～03）

- **使用者輸入**：以 `> ` 作為前綴回顯；工作階段名稱（`--name`）顯示在輸入列上方分隔線的右端（D-195）。
- **assistant 回答**：前後各一個空行，中間以單獨一行的固定字串 `assistant` 作為標記：

  ```
  > 2+3=?
  
  assistant
  5
  
  ```

- 標記為固定純文字，不依賴顏色，可直接 `grep '^assistant$'` 或腳本比對。
- `assistant` 標記與使用者回顯只在**互動模式**（stdin 為 TTY）印出；非 TTY（管線、`--print`、`--output-format`）不印任何裝飾，只輸出回答本文（FR-154-12）。

## 顏色（NO_COLOR）

- 標記與提示符號帶 ANSI 顏色（使用者提示 32、assistant 標記 36）。
- **僅在 stdout 為 TTY 且 `NO_COLOR` 未設定或為空字串時啟用**。
- 設定 `NO_COLOR=1`（或任意非空值）即完全停用 ANSI 顏色，符合 [no-color.org](https://no-color.org/) 慣例。
- 顏色不影響標記文字本身；`assistant` 行內容不變。

## 預打輸入（pre-type）

- 提示符出現前即可開始鍵入；所有按鍵行（含多行、Enter）在提交前不會遺失。
- 每一行 Enter 皆為一次獨立提交，與提示符出現後按 Enter 語意完全一致（不會把多行預打合併成一次提交）。
- 每行最多 64 KiB（64 * 1024 bytes）；超過時截斷至 64 KiB 並在 stderr 印出一次警告。
- 回顯：ommd 在啟動時關閉終端機的 ECHO 旗標，由程式在提示符後逐行原樣回顯剛提交的行；不會在提示符出現前外洩，也不會重複回顯。
- 預打行為與一般輸入共用同一條讀取路徑，沒有獨立分支。

## 控制字元

- `^C`：中斷 `ommd`（SIGINT）。程式收到 SIGINT／SIGTERM／SIGHUP 時會先恢復終端機的 ECHO 旗標，再以 128+signum 結束，終端機不會殘留在 no-echo 狀態。
- 其餘控制字元（如 `^D`、`^?`、Tab、方向鍵序列）原樣緩衝、不損壞畫面狀態；`^D`（EOF）會結束工作階段（`Goodbye!`）。

## 其他

- Slash 命令（如 `/help`、`/exit`、`/model`）語意不變。
- `--print` / `--output-format` 輸出不受本模式影響（byte 級不變，FR-154-08）。
- 無新增 `--no-color` 旗標；顏色控制一律用 `NO_COLOR`。
