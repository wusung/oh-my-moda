# ommd Skills 使用與開發指南

Skills 讓使用者可以定義可重用的指令 / 腳本，並透過 `/skill` 斜線命令載入或執行。
對應需求：`docs/requirements/sa/REQ-007-skills.md`。

## 目錄佈局

一個 skill 是一個目錄，內含一個 `SKILL.md`：

```
<skills-root>/<skill-name>/
├── SKILL.md      # 必填：frontmatter + 說明
└── run.sh        # 選填：可執行腳本（有此檔案時為「腳本型」skill）
```

`<skills-root>` 由設定檔的 `skills.paths` 決定（可設定多個目錄，依序搜尋）。
設定方式（`ommd.json` / `.claude/settings.json`，或以 `OMMD_SETTINGS_FILE` 指定檔案）：

```json
{
  "skills": {
    "paths": ["/home/you/.config/ommd/skills", ".ommd/skills"],
    "auto_load": false
  }
}
```

未設定 `paths` 時預設為空（不搜尋任何目錄）。

## SKILL.md 格式

```markdown
---
name: hello
description: 示範用的 skill
script: run.sh        # 選填，預設為目錄下的 run.sh
timeout_secs: 30      # 選填，預設 30，上限 300
---
（正文：此 skill 的說明；若無腳本，執行時會原樣輸出這段內容）
```

欄位規則：

| 欄位 | 必填 | 說明 |
|------|------|------|
| `name` | 是 | skill 名稱；只能含 `a-z A-Z 0-9 - _ .`，不可為 `.`/`..`，長度 ≤ 64 |
| `description` | 否 | 簡短說明，顯示於 `/skill available` |
| `script` | 否 | 相對於 skill 目錄的腳本路徑（預設 `run.sh`）；解析後必須位於 skill 目錄內 |
| `timeout_secs` | 否 | 腳本執行逾時秒數，預設 30，上限 300 |

`name` 不需要與目錄同名，但建議一致。

## 使用方式

```
/skill <name> [args...]   執行 skill（腳本型：執行腳本並回傳輸出；prompt 型：輸出 SKILL.md 正文）
/skill available          列出所有已安裝的 skills（掃描 paths，不需先 load）
/skill load <name>        載入（驗證）skill 到本次 session
/skill list               列出已載入的 skills
/skill remove <name>      卸載 skill
/skill help               顯示說明
```

範例：

```console
> /skill available
Installed skills:
  hello - 示範用的 skill [script] (/home/you/.config/ommd/skills/hello)
> /skill hello arg1 arg2
hello, arg1 arg2!
```

## 執行環境（沙盒，NFR-007-03）

腳本透過 `tokio::process::Command` 執行，環境經過消毒：

- `env_clear()` 後僅帶入 `PATH`、`HOME`、`LANG`、`TMPDIR`（若存在），以及 `OMMD_SKILL_NAME`、`OMMD_SKILL_DIR`
- 工作目錄（cwd）設為 skill 目錄
- 逾時強制結束（預設 30 秒，`timeout_secs` 可調，上限 300 秒）
- stdout/stderr 皆被捕獲；非零退出碼時，錯誤訊息包含退出碼與 stderr 內容

注意：這是**基本防護**（限制環境變數與逾時），不是完整的安全隔離（無 namespace/sandbox 強隔離）。
請勿安裝來源不可信的 skill。腳本不一定要有執行位元；無 `+x` 時會以 `sh <script>` 執行。

## 錯誤行為

- skill 不存在：回傳 `Failed to load skill '<name>': ...`，不會崩潰
- 腳本非零退出：回傳 `Skill '<name>' failed: ...` 並附 stderr，不會崩潰
- 腳本逾時：回傳 timeout 錯誤並終止子行程
- skill 名稱含路徑穿越字元（如 `../`）：在解析階段即被拒絕

## Prompt-only skills

沒有腳本（也無 `script:` 欄位且無 `run.sh`）的 skill，執行時回傳 `SKILL.md` 正文，
用於「注入指引」型的用途（類似 Claude Code 的 prompt skills）。

## 限制與已知取捨

- skill 不會自動向 agent 註冊新 tool；腳本型 skill 透過 `/skill <name>` 執行
- `skills.paths` 預設為空，需以設定檔明確指定
- 社群 skill 庫（NFR-007-04）未內建索引；可將任意目錄加入 `paths` 即可使用第三方 skill
- skill 間的相依、版本控制（REQ-007 開放問題）本版未處理
