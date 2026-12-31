# ommd Skills 使用與開發指南

Skills 讓使用者可以定義可重用的指令，並透過 `/<名稱>` 或 `/skill` 斜線命令載入。
對應需求：`docs/requirements/sa/REQ-007-skills.md`。

## 目錄佈局

一個 skill 是一個目錄，內含一個 `SKILL.md`：

```
<skills-root>/<skill-name>/
├── SKILL.md      # 必填：frontmatter + 說明
└── run.sh        # 選填：腳本；不會自動執行（見「執行腳本」）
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
---
（正文：叫用時送給模型的指引）
```

欄位規則：

| 欄位 | 必填 | 說明 |
|------|------|------|
| `name` | 是 | skill 名稱；只能含 `a-z A-Z 0-9 - _ .`，不可為 `.`/`..`，長度 ≤ 64 |
| `description` | 否 | 簡短說明，顯示於 `/skill available` |

`name` 不需要與目錄同名，但建議一致。

## 使用方式

```
/skill <name> [args...]   在畫面印出 SKILL.md 正文（不送模型、不執行任何命令）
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
  hello - 示範用的 skill (/home/you/.config/ommd/skills/hello)
```

## 執行腳本

叫用 skill 只載入正文（v0.12.0 起，尚未出版）。目錄中的 `run.sh` 與舊欄位 `script`、`timeout_secs` 會被忽略並警告。要執行腳本：

- 由模型以 `Bash` 工具執行；或
- 在正文寫內嵌命令 `` !`bash ${CLAUDE_SKILL_DIR}/run.sh $ARGUMENTS` ``。

兩者都受權限規則、沙箱與 managed 設定限制。內嵌命令的規則見 `docs/usage.md`「在技能內文執行命令」。

## 錯誤行為

- skill 不存在：回傳 `Failed to load skill '<name>': ...`，不會崩潰
- skill 名稱含路徑穿越字元（如 `../`）：在解析階段即被拒絕

## 限制與已知取捨

- skill 不會自動向 agent 註冊新 tool
- `skills.paths` 預設為空，需以設定檔明確指定
- 社群 skill 庫（NFR-007-04）未內建索引；可將任意目錄加入 `paths` 即可使用第三方 skill
- skill 間的相依、版本控制（REQ-007 開放問題）本版未處理
