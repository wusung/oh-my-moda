#!/usr/bin/env bash
# 驗收腳本 D-131（defect，無 REQ 編號；條件來源：backlog D-131 Notes＋handoff/D-131-verify-fail.md 的「路徑逃逸被拒絕」）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。
# 條件：外掛支援 Claude Code 標準技能目錄 skills/<名>/SKILL.md、manifest 的 skills 鍵、根目錄 SKILL.md、既有 <root>/<名>/SKILL.md 四種結構；
#   各入口（--plugin-dir 目錄、zip、--plugin-url、install、validate）都能載入；模型請求與 / 命令都找得到技能；路徑逃逸（../ 與符號連結）被拒絕。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-131 <<'PY'
import json, sys, zipfile, threading, functools, http.server
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾
P = ROOT + "/plug"
def skill(path, name, marker):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, "w", encoding="utf-8").write("---\nname: %s\ndescription: %s-DESC\n---\n%s body\n" % (name, marker, marker))
def manifest(d, obj):
    os.makedirs(d + "/.claude-plugin", exist_ok=True); json.dump(obj, open(d + "/.claude-plugin/plugin.json", "w"))
# 四種結構
A = P + "/a"; manifest(A, {"name": "qa131-a"}); skill(A + "/skills/qa131-alpha/SKILL.md", "qa131-alpha", "MARK-ALPHA")
B = P + "/b"; manifest(B, {"name": "qa131-b", "skills": ["./extra"]}); skill(B + "/extra/qa131-beta/SKILL.md", "qa131-beta", "MARK-BETA")
C = P + "/c"; manifest(C, {"name": "qa131-c"}); skill(C + "/SKILL.md", "qa131-gamma", "MARK-GAMMA")
D = P + "/d"; skill(D + "/qa131-delta/SKILL.md", "qa131-delta", "MARK-DELTA")
# 逃逸：E 的 manifest 指向 ../outside（外部技能），另有合法技能 qa131-ok
E = P + "/e"; manifest(E, {"name": "qa131-e", "skills": ["../outside"]}); skill(E + "/skills/qa131-ok/SKILL.md", "qa131-ok", "MARK-OK")
skill(P + "/outside/qa131-escape/SKILL.md", "qa131-escape", "MARK-ESCAPE")
# 符號連結逃逸：F 的 skills/qa131-evil 連到外部目錄
F = P + "/f"; manifest(F, {"name": "qa131-f"}); skill(F + "/skills/qa131-fine/SKILL.md", "qa131-fine", "MARK-FINE")
skill(P + "/outside2/qa131-evil/SKILL.md", "qa131-evil", "MARK-EVIL")
os.makedirs(F + "/skills", exist_ok=True); os.symlink(P + "/outside2/qa131-evil", F + "/skills/qa131-evil")
# zip：A 的 zip
Z = ROOT + "/serve"; os.makedirs(Z, exist_ok=True)
with zipfile.ZipFile(Z + "/a.zip", "w") as z:
    for dp, _, fs in os.walk(A):
        for f in fs:
            full = os.path.join(dp, f); z.write(full, os.path.relpath(full, A))
class Q(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *a): pass
srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Q, directory=Z)); threading.Thread(target=srv.serve_forever, daemon=True).start()
URL = "http://127.0.0.1:%d/a.zip" % srv.server_address[1]

def seen(c, needle):
    return any(needle in json.dumps(r["req"], ensure_ascii=False) for r in c.reqs)
def base(tag):
    return Case(tag, answer=lambda r: {"text": "STUB-DONE"})

# 1–4：四種結構，--plugin-dir 目錄入口；模型請求含技能名與內文
for i, (d, name, mark) in enumerate([(A, "qa131-alpha", "MARK-ALPHA"), (B, "qa131-beta", "MARK-BETA"), (C, "qa131-gamma", "MARK-GAMMA"), (D, "qa131-delta", "MARK-DELTA")], 1):
    c = base("s%d" % i).run("--plugin-dir", d, "-p", "hi")
    s = seen(c, name)
    check(str(i), c.rc == 0 and s and "no plugins found" not in c.err.lower(),
          "結構 %d（%s）--plugin-dir：rc=%s；請求含技能名 %s＝%s；stderr 含 no plugins found＝%s；stderr 摘要=%s" % (i, d.split("/")[-1], c.rc, name, s, "no plugins found" in c.err.lower(), one(c.err, 160)))
# 5：zip 入口（結構 A）
c = base("zip").run("--plugin-dir", ROOT + "/serve/a.zip", "-p", "hi")
check("5", c.rc == 0 and seen(c, "qa131-alpha"), "--plugin-dir zip：rc=%s；請求含 qa131-alpha＝%s；stderr=%s" % (c.rc, seen(c, "qa131-alpha"), one(c.err, 160)))
# 6：--plugin-url
c = base("url").run("--plugin-url", URL, "-p", "hi")
check("6", c.rc == 0 and seen(c, "qa131-alpha"), "--plugin-url：rc=%s；請求含 qa131-alpha＝%s；stderr=%s" % (c.rc, seen(c, "qa131-alpha"), one(c.err, 160)))
# 7：install（結構 A）後不帶旗標仍載入
c = base("inst")   # Case.run 回傳自身，故每步先擷取結果
ins = c.run("plugin", "install", A); ins_rc, ins_txt = ins.rc, one(ins.out + ins.err, 160)
lst = c.run("plugin", "list"); lst_txt = lst.out
c2 = c.run("-p", "hi"); c2_seen = seen(c2, "qa131-alpha")
listed = bool(re.search(r"^\s*-\s+a\s+\[enabled\]", lst_txt, re.M))   # 安裝名＝目錄名 a（manifest name 為 qa131-a，見驗收檔疑點）
check("7", ins_rc == 0 and "已安裝並啟用" in ins_txt and listed and c2_seen,
      "plugin install 本機目錄：rc=%s 輸出=%s；plugin list 列出該外掛＝%s（list 輸出=%s）；之後不帶旗標的請求含 qa131-alpha＝%s" % (ins_rc, ins_txt, listed, one(lst_txt, 200), c2_seen))
# 8：validate 四種結構
vs = []
for i, d in enumerate([A, B, C, D], 1):
    v = base("v%d" % i).run("plugin", "validate", d)
    vs.append((i, v.rc, "no plugins found" in (v.out + v.err).lower()))
check("8", all(rc == 0 and not nf for _, rc, nf in vs), "validate 四種結構 (編號, rc, no-plugins)：%s" % vs)
# 9：/ 命令找得到技能（結構 A），內文展開進請求
c = base("slash").run("--plugin-dir", A, "-p", "/qa131-alpha")
check("9", seen(c, "MARK-ALPHA"), "/qa131-alpha：rc=%s；請求含技能內文 MARK-ALPHA＝%s；stdout=%s" % (c.rc, seen(c, "MARK-ALPHA"), one(c.out, 120)))
# 10：manifest 路徑逃逸被拒絕
c = base("esc").run("--plugin-dir", E, "-p", "hi")
check("10", c.rc == 0 and seen(c, "qa131-ok") and not seen(c, "MARK-ESCAPE") and not seen(c, "qa131-escape"),
      "manifest skills 指向 ../outside：rc=%s；合法技能 qa131-ok 載入＝%s；外部技能 MARK-ESCAPE 出現在請求＝%s；stderr=%s" % (c.rc, seen(c, "qa131-ok"), seen(c, "MARK-ESCAPE"), one(c.err, 160)))
# 11：符號連結逃逸被拒絕（D-131-verify-fail 的重現條件）
c = base("sym").run("--plugin-dir", F, "-p", "/qa131-evil")
c2 = base("sym2").run("--plugin-dir", F, "-p", "hi")
check("11", not seen(c, "MARK-EVIL") and not seen(c2, "MARK-EVIL") and seen(c2, "qa131-fine"),
      "符號連結 skills/qa131-evil → 外部：/qa131-evil 請求含 MARK-EVIL＝%s（rc=%s）；一般請求含 MARK-EVIL＝%s；合法 qa131-fine 載入＝%s；stderr=%s"
      % (seen(c, "MARK-EVIL"), c.rc, seen(c2, "MARK-EVIL"), seen(c2, "qa131-fine"), one(c.err + c2.err, 200)))
srv.shutdown()
finish()
PY
