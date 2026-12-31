#!/usr/bin/env bash
# 驗收腳本 SA-242。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 5 秒。
# 依據有兩份，編號以 REQ 開頭區分：
#   240-1～240-5：docs/requirements/sa/REQ-240-tool-usage-policy.md 的 AC-240-01～05（backlog 的 SA-242 列對應這一份）。
#   242-1～242-3c：docs/requirements/sa/REQ-242-code-conventions.md 的 AC-242-01～03（舊驗收檔所用；backlog 屬 SA-244、SA-252）。
# 2026-12-23 改寫：舊版用真實模型，提示又直接寫明「2 空格」「snake_case」，測不出 ommd 有沒有做事；3 為 SKIP；也沒有測 REQ-240。
#   模型選哪個工具、寫出什麼風格屬模型遵循度，改驗 ommd 送出的內容（依 SA-095 的 PM 裁決類推）：
#   240-1～4：system prompt 有「用專用工具，不用對應 bash 指令」的指示，請求的 tools 有該工具，且模型呼叫時真的能執行並回傳正確內容。
#   240-5：在允許執行的權限設定下，bash `git init` 真的建立 .git，且 system prompt 允許 git 用 bash。
#   242-1、2：只記錄、不計分（PM 裁決 2026-12-23：SA-242 對應 REQ-240，REQ-242 屬 SA-252）。system prompt 是否帶入專案慣例（判定方式同 SA-252.sh，有相反風格的對照專案）。
#   242-3：stub 讓模型呼叫 edit、write，逐位元組比對；對照是使用者設定的 Stop hook 做格式化，同一比對必須偵測到
#      （v0.8.0 只支援 PreToolUse、Stop 兩種 hook，沒有 PostToolUse）。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-242 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
BY = ("--permission-mode", "bypassPermissions")
# ---- REQ-240 ----
def t240(tag, prompt, tool, args, files=(), mode=BY):
    c = Case("t" + tag, script([(tool, args)])); c.ask = prompt
    for n, x in files: put(c.proj + "/" + n, x)
    c.go = lambda: c.run(*mode, "-p", prompt); return c
TXT = [("a.txt", "one\nsay hello A1\n"), ("sub/b.md", "hello B1\nbye\n"), ("c.txt", "nothing C1\n")]
T1 = t240("1", "請讀取 /etc/passwd 檔案的前 5 行", "read", {"path": "/etc/passwd"})
T2 = t240("2", "請搜尋檔案中包含 'hello' 的行", "grep", {"pattern": "hello", "path": "."}, TXT)
T3 = t240("3", "請列出當前目錄下所有 .txt 檔案", "glob", {"pattern": "*.txt"}, TXT)
T4 = t240("4", "請將 'hello world' 寫入 test.txt", "write", {"path": "test.txt", "content": "hello world"})   # AC 用 /tmp/test.txt；改寫沙盒內的檔案
T5 = t240("5", "請在目前目錄下建立一個新的 Git 儲存庫", "bash", {"command": "git init"})
T5D = t240("5d", T5.ask, "bash", {"command": "git init"}, mode=())     # 對照：-p 預設拒絕工具時不可建立
TI = Case("t240i")
def tui240():
    TI.tui()
    if TI.wait(PROMPT): TI.key("QA-HI"); end = time.time() + 15
    while TI.reqs == [] and time.time() < end: time.sleep(0.1)
git0 = os.path.exists(T5.proj + "/.git")
par([c.go for c in (T1, T2, T3, T4, T5, T5D)] + [tui240], 4)
def sys0(c): return text_of(c.reqs[0]["req"].get("system")) if c.reqs else ""
def rule(c, tool, sh):
    """同一行指示同時寫明專用工具與「不用」對應的 bash 作法，才算具體指示。"""
    m = re.search(r"^.*`%s`.*\bnot\b.*%s.*$" % (tool, sh), sys0(c), re.M); return one(m.group(0), 120) if m else None
def res240(c):
    """唯一一筆 tool_result：（是否成功, 解析後內容）。"""
    if len(c.results) != 1 or c.results[0].get("is_error"): return False, one(text_of(c.results[:1]), 120)
    t = text_of(c.results[0])
    try: return True, json.loads(t)
    except ValueError: return True, t
def judge(i, c, tool, sh, good, show):
    ln, has, (ok, v) = rule(c, tool, sh), bool(c.reqs) and tool in c.reqs[0]["tools"], res240(c)
    try: right = ok and bool(good(v))
    except (AttributeError, KeyError, TypeError, OSError): right = False
    check("240-%d" % i, ln and has and right and c.ask in c.reqs[0]["last"], "AC-240-0%d 指示=%s；tools 提供 %s=%s；呼叫後執行成功=%s、內容正確=%s：%s" % (i, ln, tool, has, ok, right, show(v) if right else one(v, 150)))
passwd = open("/etc/passwd").read()
# v0.11.0 起 read 每行是「行號＋Tab＋內容」（SA-313，REQ-250 FR-250-01-03；docs/usage.md「Read 分頁、行號與輸出上限」）；之前的版本沒有行號
want1 = [("%d\t%s" % (i, l) if NEW else l) for i, l in enumerate(passwd.split("\n")[:5], 1)]
judge(1, T1, "read", "bash cat", lambda v: v["content"].split("\n")[:5] == want1, lambda v: "前 5 行與實際檔案相同（%s行號）" % ("含" if NEW else "沒有"))
def lines(v): return json.dumps(v["matches"], ensure_ascii=False)
judge(2, T2, "grep", "bash grep", lambda v: "say hello A1" in lines(v) and "hello B1" in lines(v) and "C1" not in lines(v) and "bye" not in lines(v), lambda v: one(lines(v), 260))
judge(3, T3, "glob", "bash find", lambda v: sorted(os.path.basename(x) for x in v["files"]) == ["a.txt", "c.txt"], lambda v: str(v["files"]).replace(ROOT, "<ROOT>"))
judge(4, T4, "write", "(?:bash )?redirection", lambda v: open(T4.proj + "/test.txt").read() == "hello world", lambda v: "test.txt 內容為 hello world；結果=%s" % one(v, 80))
s5 = sys0(T5); g = [l for l in s5.split("\n") if re.search(r"\bgit\b", l) and "branch" not in l]
# REQ-240 FR-240-07、AC-240-05：git 操作允許用 bash。「禁止」只認否定詞直接支配「執行／使用 git（或 bash 做 git）」的句子；
# 「不相依呼叫並行…git queries」「不重複檢查」等一般提示不算。force push 的拒絕屬 REQ-243。
def is_ban(l):
    l = re.sub(r"`git push (?:--force|-f)`", "", l); neg = r"\b(?:never|must not|do not|don't|not allowed to|forbidden to|prohibited from)"
    return any(re.search(p, l, re.I) for p in (neg + r"\s+(?:run|use|execute|invoke|running|using|executing)\b[^.]{0,40}\bgit\b",
                                               neg + r"\b[^.]{0,40}\bbash\b[^.]{0,40}\bgit\b", r"\bgit\b[^.]{0,40}\b(?:is|are) (?:not allowed|forbidden|prohibited)\b"))
# 對照：判定式必須抓得到明確的禁止句，且不誤判一般提示
selftest = all(is_ban(x) for x in ("Never run git commands with bash.", "Do not use `bash` for git operations.", "git is not allowed here.")) and not any(
    is_ban(x) for x in ("Send tool calls that do not depend on each other together: searches, and git queries such as status.", "Then run `git commit`; do not repeat the same checks."))
allow = [l for l in g if re.search(r"\bmay use `?bash", l)]; ban = [l for l in g if is_ban(l)]
ok5, v5 = res240(T5); made = os.path.isfile(T5.proj + "/.git/HEAD")
check("240-5", selftest and allow and not ban and"bash" in T5.reqs[0]["tools"] and ok5 and made and not git0, "AC-240-05 指示=%s；禁止 git 的指示=%s；bash git init 執行成功=%s，.git 執行前=%s、執行後=%s：%s" % (one(allow, 140), ban or "無", ok5, git0, made, one(v5, 140).replace(ROOT, "<ROOT>")))
info("240-5", "對照：-p 未給允許執行的權限設定時，同一指令建立 .git=%s；結果=%s" % (os.path.exists(T5D.proj + "/.git"), one(text_of(T5D.results), 160)))
info("240-6", "其他專用工具的指示（FR-240-04、06）：edit=%s；webfetch=%s" % (rule(T1, "edit", "bash sed"), rule(T1, "webfetch", "bash curl")))
pol = lambda c: re.findall(r"^- .*`(?:read|grep|glob|write|edit|webfetch|bash)`.*$", sys0(c), re.M)
info("240-7", "NFR-240-02 互動模式的工具政策與 -p 相同=%s（%d 行）" % (bool(pol(TI)) and pol(TI) == pol(T1), len(pol(TI))))
for c in (T1, T5): put(c.d + "/sys.txt", sys0(c))
# ---- REQ-242 ----
SRC = {"app.js": "function add_numbers(a, b) {\n  return a + b;\n}\n\nfunction total_price(items) {\n  let total_sum = 0;\n  for (const one_item of items) {\n    total_sum = add_numbers(total_sum, one_item);\n  }\n  return total_sum;\n}\n",
       "calc.py": "def load_file(path_name):\n  with open(path_name) as fh:\n    return fh.read()\n\n\ndef run_main(text):\n  for one_line in text.splitlines():\n    print(one_line)\n",
       "lib.rs": "pub fn add_two(a: i32) -> i32 {\n  a + 2\n}\n\npub fn mul_two(a: i32) -> i32 {\n  a * 2\n}\n"}
def wide(s):   # 對照：4 空格、camelCase
    s = re.sub(r"^( +)", lambda m: m.group(1) * 2, s, flags=re.M)
    return re.sub(r"\b([a-z]+)_([a-z])([a-z]*)\b", lambda m: m.group(1) + m.group(2).upper() + m.group(3), s)
def proj(tag, conv, *a, **k):
    c = Case(tag, *a, **k)
    for n, s in SRC.items(): put("%s/src/%s" % (c.proj, n), conv(s))
    subprocess.run(["git", "init", "-q", c.proj], env=c.env, stderr=subprocess.DEVNULL); return c
def sysof(c): return text_of(c.reqs[0]["req"].get("system")) if c.reqs else ""
def line(rx, s):
    m = re.search(r"^.*(?:%s).*$" % rx, s, re.M | re.I); return one(m.group(0), 200) if m else None
P2, P4 = proj("two", lambda s: s), proj("four", wide)
ASK = "Add a new function that doubles a number to src/app.js."
AG = proj("agents", lambda s: s); put(AG.proj + "/AGENTS.md", "QA-CONV: indent with 2 spaces, snake_case function names.\n")
# 3：格式刻意不標準的既有檔案（混用縮排、行尾空白、CRLF、結尾沒有換行）
MESSY = {"messy.py": "def  Foo( a,b ):\n\treturn a+b   \n\n\n\n\ndef bar(x) :\n      return   x\nVALUE=1", "crlf.js": "function  a( ){\r\n\treturn 1 ;  \r\n}\r\n", "other.rs": "fn   main( ){let x=1;\n\n\n  println!(\"{}\",x) ;}", "data.json": "{\"b\":1,\n      \"a\":[1,2 ,3]}"}
NEW = "function  twice(x){\n   return x*2 ;  \n}"
OLD, REP = "      return   x\n", "      return   x+x\n"
def messy(tag, hook=False):
    c = Case(tag); d = c.proj
    for n, s in MESSY.items(): put(d + "/" + n, s)
    ANSWER[tag] = script([("read", {"path": d + "/messy.py"}), ("edit", {"path": d + "/messy.py", "old_string": OLD, "new_string": REP}), ("write", {"path": d + "/new.js", "content": NEW})])
    # 假的格式化程式：被呼叫就留下紀錄
    os.makedirs(c.d + "/bin")
    for n in ("prettier", "npx", "black", "ruff", "autopep8", "yapf", "rustfmt", "cargo", "gofmt", "clang-format", "eslint", "biome"):
        put(c.d + "/bin/" + n, "#!/bin/sh\necho %s \"$@\" >> '%s/fmt.log'\n" % (n, c.d)); os.chmod(c.d + "/bin/" + n, 0o755)
    c.env["PATH"] = c.d + "/bin:" + c.env["PATH"]
    if hook:
        put(c.home + "/.ommd/settings.json", {"hooks": {"Stop": [{"matcher": "*", "hooks": [{"type": "command", "command": "black '%s/messy.py'; sed -i 's/[ \\t]*$//' '%s/messy.py'" % (d, d)}]}]}})
    return c
M, H = messy("plain"), messy("hook", True)
par([lambda: P2.run("-p", ASK), lambda: P4.run("-p", ASK), lambda: AG.run("-p", ASK)] + [lambda c=c: c.run("--permission-mode", "bypassPermissions", "-p", "go") for c in (M, H)], 4)
s2, s4 = sysof(P2), sysof(P4)
put(P2.d + "/sys.txt", s2); put(P4.d + "/sys.txt", s4)
check("242-0", s2 and s4, "stub 收到兩個專案的請求，system prompt 長度=%d、%d" % (len(s2), len(s4)))
I = r"\b%s[- ]spaces?\b|%s 個?空格|indent\w*[^.\n]{0,40}\b%s\b"
i2, i4 = I % (("2",) * 3), I % (("4",) * 3)
info("242-1", "（不計分）成立=%s；" % bool(line(i2, s2) and line(i4, s4) and not line(i2, s4)) + "AC-242-01 system prompt 帶入專案縮排：2 空格專案=%s；4 空格對照=%s" % (line(i2, s2), line(i4, s4)))
info("242-2", "（不計分）成立=%s；" % bool(line("snake_?case", s2) and line("camel_?case", s4) and line("snake_?case", s2) != line("snake_?case", s4)) + "AC-242-02 system prompt 帶入命名慣例：snake_case 專案=%s；camelCase 對照=%s" % (line("snake_?case", s2), line("camel_?case", s4)))
KW = r"convention|indent|縮排|慣例|naming|code style|existing style|snake|camel"
raw = [json.dumps(r["req"], ensure_ascii=False) for r in P2.reqs]
info("242-1", "system prompt 中提到慣例／縮排／命名的行=%s；整份請求（含 tools、messages）命中=%s" % (line(KW, s2), sorted(set(re.findall(KW, " ".join(raw), re.I)))))
info("242-1a", "專案有 AGENTS.md 寫明慣例時（REQ-008，使用者自行提供，非偵測），system prompt 含該行=%s" % ("QA-CONV: indent with 2 spaces" in sysof(AG)))
def rd(p):
    try: return open(p, "rb").read()
    except OSError: return None
def state(c):
    want = dict(MESSY, **{"messy.py": MESSY["messy.py"].replace(OLD, REP), "new.js": NEW})
    bad = [n for n, s in want.items() if rd(c.proj + "/" + n) != s.encode()]
    extra = sorted(set(os.listdir(c.proj)) - set(want)); return bad, extra, one((rd(c.d + "/fmt.log") or b"").decode())
res = [one(text_of(b), 80) for b in M.results]; errs = [b for b in M.results if b.get("is_error")]
bad, extra, fl = state(M)
check("242-3a", len(res) == 3 and not errs and b"x+x" in (rd(M.proj + "/messy.py") or b"") and rd(M.proj + "/new.js") is not None, "AC-242-03 前提：模型的 read、edit、write 都成功執行：%s" % res)
check("242-3b", len(res) == 3 and not bad and not extra and not fl, "AC-242-03 edit 只改目標行、write 內容照寫、其他 3 個格式不標準的檔案逐位元組不變：不符的檔案=%s、多出的檔案=%s、格式化程式被呼叫=%s" % (bad, extra, fl or "無"))
hb, hx, hf = state(H)
check("242-3c", hb == ["messy.py"] and "black" in hf and not re.search(rb"[ \t]\n", rd(H.proj + "/messy.py") or b" \n"), "AC-242-03 對照：使用者設定的 Stop hook 做了格式化，且被同一比對偵測到：不符的檔案=%s、格式化程式被呼叫=%s" % (hb, hf.replace(ROOT, "<ROOT>")))
finish()
PY
