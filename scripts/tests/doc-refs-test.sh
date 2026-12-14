#!/usr/bin/env bash
# 文件交叉引用檢查（CI lint 阻擋項）：AGENTS.md 規則索引、workflow skill reference、腳本註解之間的引用不得斷鏈。
# 用法：bash scripts/tests/doc-refs-test.sh       相依：bash 4+、GNU grep -P、coreutils（不用 rg／python）
# 檢查對象：repo 根（本檔位置推得；SRC=<repo 根> 可覆寫）。
# 輸出：每個斷鏈一行 `BROKEN <類型> <檔案>:<行> <引用>`；最後一行 `E2E PASS <n>` 或 `E2E FAIL <失敗數>/<總數>`；exit 0／1。
#
# 檢查項（類型）：
#   index-file     AGENTS.md「## 規則索引」表每列第 3 欄的 `reference/<x>.md` 存在。
#   ref-file       AGENTS.md、SKILL.md、reference/*.md、腳本（scripts/**/*.sh、scripts/git-hooks/*、scripts/hooks/*）
#                  任一行出現的 `reference/<x>.md`（含 `skill reference/<x>.md`、絕對路徑寫法；不含 `reference/*.md` 萬用）
#                  一律解析為 .claude/skills/oh-my-moda-workflow/reference/<x>.md，須存在。
#   md-link        SKILL.md、reference/*.md 的相對 markdown 連結 `](<x>.md)` 以該檔所在目錄解析，須存在。
#   section-index  「原 <章節>」引用須在 AGENTS.md 規則索引表第 1 欄找得到。
#   section-anchor 同一行能判定引用的是哪個 reference 檔時，該檔須有對應錨點。
#   script-path    腳本「註解」中的 `scripts/<name>.sh`（含 /home/ubuntu/Workspace/oh-my-moda/scripts/<name>.sh，
#                  去前綴轉 repo 相對路徑）須存在。程式碼行（例：release-e2e.sh 造的假檔）不檢查。
#
# 「原 §N」比對規則（2026-12-08 盤點 AGENTS.md、skill、scripts/ 現有寫法後訂定）：
#   盤點結果（「原 」後接章節的出現處）：`原 Git Worktree §N` 20、`原 AGENTS.md Git Worktree §N` 4、`原 §N`／`原 §N.M`
#   約 20（含 `原 §4.2 C`、`原 §4.2 A～D`、`原 §1～3` 區間）、`原 AGENTS.md §2 …` 1、英文章名（Status、Notes、
#   Multi-Instance Roles、Platform 部署、Shared Agent Skill/Script）約 8、中文章名（產品原則）2；
#   非章節的「原 」：`原 Task ID` 5（原任務編號）、`還原 HOME`、`原 4a`／`原 5`（reference 內部編號，無 §）、
#   `原 session`／`原 dev-N` 等小寫字。據此：
#   1. 只認「原」＋半形空白，且「原」前一字不是 CJK 統一表意字（排除「還原 HOME」「復原 …」）；可接 `AGENTS.md `、`頂層 `。
#   2. 章節號：`(Git Worktree )?§N(.M)?(～K)?`。有 Git Worktree 前綴→鍵 `GW§N`，否則鍵 `§N`（頂層）。
#      `～K` 展開成 N..K 每個都要對得到；`§4.2 C`、`§4.1 A／B` 的字母小節忽略。
#      一個「原」只取第一個章節：`原 Git Worktree §1～5、§3` 的 §3 屬頂層還是 Git Worktree 從文字無法判定，不猜。
#   3. 章名：大寫開頭的英文詞串（`Platform 部署` 取 `Platform`），或索引表裡出現的中文章名（目前 產品原則、推進器）；
#      小寫開頭（session、dev-N、worktree）與停用詞 `Task ID` 不當章節。小寫章名（例：changelog）因與一般用字
#      無法區分，不檢查。
#   4. 對應：鍵完全相同才算中（`§4.9` 不會退到 `§4`，避免不存在的小節被放過）。章名以「整詞前綴」比對（`Multi-Instance` ≡
#      `Multi-Instance Roles`）。
#   5. 索引表第 1 欄以「、」分項並沿用前綴：`Git Worktree §7、§8` 的 §8 為 `GW§8`；`頂層 §3` 或章名項把前綴重設為頂層。
#   6. 錨點：reference 檔第 3 行「本檔為…正本（原 …）」與標題行 `## …（原 …）` 依第 5 點同法解析成該檔的錨點集合。
#      引用檔判定＝同一行「原」之前最後出現的 `reference/<x>.md` 或裸 `<x>.md`（reference 檔內沒寫則為本檔）；
#      判定出的檔不在 reference/ 目錄（例：AGENTS.md、tasks/*.md）就只做 section-index。
#   不做：沒有「原」的 `§N` 引用（reference 內部章節號，如 `§8.3`、`§4.2 D`）；索引表每一項在 reference 檔都有錨點
#   （索引用簡稱、錨點散在內文，無法機械判定）。
#   範圍：docs/、handoff/、tasks/ 等歷史紀錄不檢查。
set -u
export LC_ALL=C.UTF-8
ROOT=${SRC:-$(cd "$(dirname "$0")/../.." && pwd)}
cd "$ROOT" || { echo "E2E FAIL 1/1"; exit 1; }
SK=.claude/skills/oh-my-moda-workflow
REF=$SK/reference
TOTAL=0 FAIL=0

ok() { TOTAL=$((TOTAL + 1)); }
broken() { TOTAL=$((TOTAL + 1)); FAIL=$((FAIL + 1)); echo "BROKEN $1 $2 $3"; }

# 「原」前一字不得是 CJK 統一表意字（排除「還原」「復原」）。不用 \p{Han}：PCRE2 依 Script_Extensions 把「、」也算 Han，
# 會漏掉「（swe-N、原 §8）」這類寫法。grep -P 必須在 UTF-8 模式，先自我檢查。
NOHAN='(?<![\x{3400}-\x{4DBF}\x{4E00}-\x{9FFF}])'
if ! printf 'a、原 §1\n' | grep -qP "${NOHAN}原 §" 2>/dev/null || printf '還原 §1\n' | grep -qP "${NOHAN}原 §" 2>/dev/null; then
  broken env "$0:0" "grep -P 不支援 UTF-8（LC_ALL=C.UTF-8）"; echo "E2E FAIL $FAIL/$TOTAL"; exit 1
fi

# ---- 解析「、」分項的章節清單，輸出鍵（每行一個）：GW§N、§N(.M)、N:<章名>
parse_items() {
  local seg=$1 item prefix="" a b i name
  while IFS= read -r item; do
    item=${item#"${item%%[![:space:]]*}"}
    item=${item#AGENTS.md }
    if [[ $item == 頂層* ]]; then prefix=""; item=${item#頂層}; item=${item# }; fi
    if [[ $item == "Git Worktree"* ]]; then prefix=GW; item=${item#Git Worktree}; item=${item# }; fi
    if [[ $item =~ ^§([0-9]+)(\.[0-9]+)?(～([0-9]+))? ]]; then
      a=${BASH_REMATCH[1]}; b=${BASH_REMATCH[4]}
      if [ -n "$b" ] && [ -z "${BASH_REMATCH[2]}" ]; then
        for ((i = a; i <= b; i++)); do echo "$prefix§$i"; done
      else
        echo "$prefix§$a${BASH_REMATCH[2]}"
      fi
    elif [[ $item =~ ^([A-Za-z][A-Za-z/ -]*[A-Za-z/]|[A-Za-z]) ]]; then
      prefix=""; name=${BASH_REMATCH[1]}
      [ "$name" = "Task ID" ] || echo "N:$name"
    elif [ -n "$item" ]; then
      prefix=""; name=${item%%[「」：（(）) ]*}
      [ -n "$name" ] && echo "N:$name"
    fi
  done <<<"${seg//、/$'\n'}"
}

# 鍵 $1 是否命中鍵集合 $2（換行分隔）：§ 鍵完全相同、章名整詞前綴
key_in() {
  local k=$1 set=$2 s
  while IFS= read -r s; do
    [ "$s" = "$k" ] && return 0
    if [[ $k == N:* && $s == N:* ]]; then
      [[ $s == "$k "* || $k == "$s "* ]] && return 0
    fi
  done <<<"$set"
  return 1
}

# ---- 1. 規則索引表
declare -A IDX_FILES=()   # 鍵 → 對應 reference 檔（空白分隔）
IDX_KEYS=""
CJK_NAMES=""
start=$(grep -n '^## 規則索引' AGENTS.md | head -1 | cut -d: -f1)
if [ -z "$start" ]; then
  broken index-file "AGENTS.md:0" "找不到「## 規則索引」"
else
  n=$((start - 1))
  while IFS= read -r line; do
    n=$((n + 1))
    [ "$n" -gt "$start" ] && [[ $line == "## "* ]] && break
    [[ $line == "|"* ]] || continue
    [[ $line == "|---"* || $line == "| 原章節"* ]] && continue
    IFS='|' read -r _ c1 _ c3 _ <<<"$line"
    f=$(printf '%s\n' "$c3" | grep -oP 'reference/[A-Za-z0-9_.-]+\.md' | head -1)
    if [ -z "$f" ]; then broken index-file "AGENTS.md:$n" "${c3:-（空）}"; continue; fi
    if [ -f "$SK/$f" ]; then ok; else broken index-file "AGENTS.md:$n" "$f"; fi
    [[ $c1 =~ ^[[:space:]]*—[[:space:]]*$ ]] && continue
    while IFS= read -r k; do
      [ -n "$k" ] || continue
      IDX_FILES[$k]="${IDX_FILES[$k]:-} ${f#reference/}"
      IDX_KEYS+="$k"$'\n'
      if [[ $k == N:* && ${k:2:1} != [A-Za-z] ]]; then CJK_NAMES+="${CJK_NAMES:+|}${k#N:}"; fi
    done < <(parse_items "$c1")
  done < <(sed -n "${start},\$p" AGENTS.md)
fi

# ---- reference 檔錨點
declare -A ANCHORS=()
for rf in "$REF"/*.md; do
  b=${rf##*/}; ANCHORS[$b]=""
  while IFS= read -r seg; do
    seg=${seg#*原 }; seg=${seg%%）*}
    ANCHORS[$b]+="$(parse_items "$seg")"$'\n'
  done < <(grep -P '^(#{1,6} .*|本檔為.*正本（.*)'"$NOHAN"'原 ' "$rf")
done

# ---- 2＋3. reference 檔引用與「原 章節」引用
SCRIPTS=()
while IFS= read -r f; do SCRIPTS+=("$f"); done < <(
  { find scripts -type f -name '*.sh'; find scripts/git-hooks scripts/hooks -maxdepth 1 -type f; } 2>/dev/null | sort -u)
DOCS=(AGENTS.md "$SK/SKILL.md" "$REF"/*.md)

MD_RE='reference/[A-Za-z0-9_.-]+\.md|(?<![/A-Za-z0-9_.-])[A-Za-z0-9_-]+\.md'
SEC_RE="${NOHAN}原 (?:AGENTS\\.md )?+(?:頂層 ?)?(?:(?:Git Worktree ?)?§[0-9]+(?:\\.[0-9]+)?(?:～[0-9]+)?|[A-Z][A-Za-z/-]*(?: [A-Z][A-Za-z/-]*)*${CJK_NAMES:+|$CJK_NAMES})"

for f in "${DOCS[@]}" "${SCRIPTS[@]}"; do
  [ -f "$f" ] || continue
  self=""; [[ $f == "$REF"/* ]] && self=${f##*/}
  prev=""; cited=""
  while IFS= read -r m; do
    l=${m%%:*}; t=${m#*:}
    [ "$l" != "$prev" ] && { prev=$l; cited=$self; }
    if [[ $t != 原\ * ]]; then
      if [[ $t == reference/* ]]; then
        if [ -f "$REF/${t#reference/}" ]; then ok; cited=${t#reference/}; else broken ref-file "$f:$l" "$t"; cited=""; fi
      else
        cited=""; [ -f "$REF/$t" ] && cited=$t
      fi
      continue
    fi
    keys=$(parse_items "${t#原 }")
    [ -n "$keys" ] || continue
    bad=""
    while IFS= read -r k; do key_in "$k" "$IDX_KEYS" || bad=1; done <<<"$keys"
    if [ -n "$bad" ]; then broken section-index "$f:$l" "$t"; else ok; fi
    [ -n "$cited" ] || continue
    bad=""
    while IFS= read -r k; do key_in "$k" "${ANCHORS[$cited]}" || bad=1; done <<<"$keys"
    if [ -n "$bad" ]; then broken section-anchor "$f:$l" "$t（reference/$cited 無此錨點）"; else ok; fi
  done < <(grep -noP "$MD_RE|$SEC_RE" "$f")
done

# ---- md-link：skill 檔內相對 markdown 連結
for f in "$SK/SKILL.md" "$REF"/*.md; do
  [ -f "$f" ] || continue
  d=${f%/*}
  while IFS= read -r m; do
    l=${m%%:*}; t=${m#*:}
    if [ -f "$d/$t" ]; then ok; else broken md-link "$f:$l" "$t"; fi
  done < <(grep -noP '\]\(\K[^)#\s:]+\.md(?=[)#])' "$f")
done

# ---- 4. 腳本註解中的 scripts/<name>.sh
for f in "${SCRIPTS[@]}"; do
  while IFS= read -r m; do
    l=${m%%:*}; c=${m#*:}
    while [[ $c =~ (/home/ubuntu/Workspace/oh-my-moda/)?(scripts/[A-Za-z0-9_./-]+\.sh) ]]; do
      p=${BASH_REMATCH[2]}; c=${c#*"${BASH_REMATCH[0]}"}
      if [ -f "$p" ]; then ok; else broken script-path "$f:$l" "${BASH_REMATCH[0]}"; fi
    done
  done < <(grep -noP '(?:^\s*#(?!!)|\s#).*' "$f" | grep -P '^[0-9]+:.*scripts/[A-Za-z0-9_./-]+\.sh')
done

if [ "$FAIL" -eq 0 ]; then echo "E2E PASS $TOTAL"; exit 0; fi
echo "E2E FAIL $FAIL/$TOTAL"; exit 1
