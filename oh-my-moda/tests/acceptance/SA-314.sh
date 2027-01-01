#!/usr/bin/env bash
# 驗收腳本 SA-314（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-294-tool-output-limits.md 的 FR-294-01～03、07～10、NFR-294-01～03；AC-294-01～06、09～13。AC-294-07 屬 MCP（SA-315）、AC-294-08 屬 Read（SA-313），不在本腳本）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 做法：127.0.0.1 stub 扮演模型，呼叫 bash／read／grep 工具；送給模型的 tool_result 即 ommd 實際產生的內文，腳本只讀該內文與 tool-results 檔案。
#       所有 session 以 OMMD_SESSIONS_DIR 指向各情境自己的沙盒目錄，不寫真實 ~/.moda。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/SA-314-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "$0")" && pwd)
python3 -I - "$SB" "$BIN" "$HERE" SA-314 <<'PY'
import sys, stat
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾

def sid(n):
    return "5e%06x-0000-4000-8000-00000000000%d" % (n, n % 10)

def sroot(tag):
    return ROOT + "/" + tag + "-sessions"

def tr_dir(tag, s):
    return sroot(tag) + "/" + s + "/tool-results"

def tr_files(tag, s):
    d = tr_dir(tag, s)
    return sorted(os.listdir(d)) if os.path.isdir(d) else []

def has_num(t, n):
    return str(n) in t or "{:,}".format(n) in t

def bash_case(tag, cmd, s, env=None, user=None, mode="bypassPermissions", calls=None, pre=None):
    e = dict(env or {}, OMMD_SESSIONS_DIR=sroot(tag))
    seq = calls if calls is not None else [("bash", {"command": cmd})]
    layers = {"user": user} if user else {}
    c = Case(tag, script(seq), env=e, **layers)
    if pre:
        pre(c.proj)
    c.run("--permission-mode", mode, "--session-id", s, "-p", "hi")
    return c

def raw(c, i=0):
    return text_of(c.results[i].get("content")) if len(c.results) > i else ""

A_CMD200K = "head -c 200000 /dev/zero | tr '\\0' a"

# ---- AC-294-01：200,000 字元 → tool_result ≤ 3,000 字元，含路徑與預覽；檔案 200,000 字元、0600
c = bash_case("01", A_CMD200K, sid(1))
t = raw(c)
files = tr_files("01", sid(1))
fp = tr_dir("01", sid(1)) + "/" + files[0] if files else ""
size_ok = bool(fp) and os.path.getsize(fp) == 200000
mode_ok = bool(fp) and stat.S_IMODE(os.stat(fp).st_mode) == 0o600
check("AC-294-01", len(t) <= 3000 and fp and fp in t and "a" * 100 in t and size_ok and mode_ok,
      "200,000 字元有效結果：tool_result=%d 字元（應≤3000）；含檔案絕對路徑=%s；檔案大小=%s（應為 200000）；權限=%s（應為 0600）"
      % (len(t), bool(fp) and fp in t, os.path.getsize(fp) if fp else None, oct(stat.S_IMODE(os.stat(fp).st_mode)) if fp else None))

# ---- AC-294-02：29,000 字元 → 完整送出，沒有建立檔案
c = bash_case("02", "head -c 29000 /dev/zero | tr '\\0' a", sid(2))
t = raw(c)
check("AC-294-02", t.count("a") >= 29000 and "tool-results" not in t and tr_files("02", sid(2)) == [],
      "29,000 字元有效結果：送給模型的 a 數量=%d（應≥29000）；含 tool-results=%s；建立檔案=%s" % (t.count("a"), "tool-results" in t, tr_files("02", sid(2))))

# ---- AC-294-03：200,000 字元、結束碼 3 → 頭尾摘錄（讀回範圍 30,000）；位置標記；無路徑；移除字數 20,000
POS = r"""awk 'BEGIN{for(i=0;i<200000;i+=10) printf "%07d--\n", i}'; exit 3"""
c = bash_case("03a", POS, sid(3))
t = raw(c)
ok3a = all(m in t for m in ["0000000--", "0025010--", "0029990--"]) and not any(m in t for m in ["0010000--", "0030000--", "0199990--"]) \
    and has_num(t, 20000) and "tool-results" not in t and 9000 <= len(t) <= 11500
check("AC-294-03a", ok3a,
      "失敗結果、沒設定：含 0000000--=%s 0025010--=%s 0029990--=%s；不含 0010000--=%s 0030000--=%s；移除字數 20000=%s；無路徑=%s；長度=%d（應約 10000）"
      % ("0000000--" in t, "0025010--" in t, "0029990--" in t, "0010000--" in t, "0030000--" in t, has_num(t, 20000), "tool-results" not in t, len(t)))

c = bash_case("03b", POS, sid(4), env={"BASH_MAX_OUTPUT_LENGTH": "150000"})
t = raw(c)
ok3b = all(m in t for m in ["0000000--", "0145010--", "0149990--"]) and not any(m in t for m in ["0029990--", "0150000--"]) \
    and has_num(t, 140000) and "tool-results" not in t and 9000 <= len(t) <= 11500
check("AC-294-03b", ok3b,
      "BASH_MAX_OUTPUT_LENGTH=150000：含 0000000--=%s 0145010--=%s 0149990--=%s；不含 0029990--=%s 0150000--=%s；移除字數 140000=%s；長度=%d"
      % ("0000000--" in t, "0145010--" in t, "0149990--" in t, "0029990--" in t, "0150000--" in t, has_num(t, 140000), len(t)))

c = bash_case("03c", "head -c 11000 /dev/zero | tr '\\0' a; exit 3", sid(5))
t1 = raw(c)
c2 = bash_case("03d", "head -c 11001 /dev/zero | tr '\\0' a; exit 3", sid(6))
t2 = raw(c2)
check("AC-294-03c", t1.count("a") >= 11000 and "tool-results" not in t1 and has_num(t2, 1001) and "tool-results" not in t2 and 9000 <= len(t2) <= 11500,
      "門檻：11,000 字元失敗結果 → a 數量=%d（應≥11000，完整送出）；11,001 字元 → 移除字數 1001=%s、長度=%d（應為頭尾摘錄）"
      % (t1.count("a"), has_num(t2, 1001), len(t2)))

# ---- AC-294-04：diff 結束碼 1 為有效結果（完整送出）；sh -c 腳本結束碼 1 為失敗（頭尾摘錄）
def mk_diff_inputs(d):
    put(d + "/a.txt", "A" * 9990 + "\n")
    put(d + "/b.txt", "B" * 9990 + "\n")
c = bash_case("04a", "diff a.txt b.txt", sid(7), pre=mk_diff_inputs)
t = raw(c)
check("AC-294-04a", t.count("A") >= 9990 and t.count("B") >= 9990 and "tool-results" not in t,
      "diff 結束碼 1（兩檔不同，輸出約 20,000 字元）：A 數量=%d、B 數量=%d（應各≥9990，完整送出）；無路徑=%s" % (t.count("A"), t.count("B"), "tool-results" not in t))

c = bash_case("04b", "sh -c 'head -c 20000 /dev/zero | tr \"\\0\" a; exit 1'", sid(8))
t = raw(c)
check("AC-294-04b", t.count("a") < 20000 and 9000 <= len(t) <= 11500 and has_num(t, 10000),
      "sh -c 腳本結束碼 1（20,000 字元）：視為失敗，a 數量=%d（應<20000，摘錄）；長度=%d；移除字數 10000=%s" % (t.count("a"), len(t), has_num(t, 10000)))

# ---- AC-294-05：bashOutputMaxChars（任何一層設定）
c = bash_case("05a", "head -c 90000 /dev/zero | tr '\\0' a", sid(9), user={"bashOutputMaxChars": 100000}, env={"BASH_MAX_OUTPUT_LENGTH": "5000"})
t = raw(c)
check("AC-294-05a", t.count("a") >= 90000 and "tool-results" not in t,
      "bashOutputMaxChars=100000＋BASH_MAX_OUTPUT_LENGTH=5000、90,000 字元：完整送出，a 數量=%d（應≥90000）；含 tool-results=%s" % (t.count("a"), "tool-results" in t))

c = bash_case("05b", "head -c 20000 /dev/zero | tr '\\0' a", sid(10), user={"bashOutputMaxChars": 1000})
t = raw(c)
check("AC-294-05b", ("tool-results" in t or "Output too large" in t or "too large" in t.lower()) and len(t) <= 3000 and len(tr_files("05b", sid(10))) == 1,
      "bashOutputMaxChars=1000（夾為 4000）、20,000 字元：存檔並給預覽=%s；tool_result=%d 字元；存檔數=%d"
      % ("tool-results" in t, len(t), len(tr_files("05b", sid(10)))))

# ---- AC-294-06：BASH_MAX_OUTPUT_LENGTH
c = bash_case("06a", "head -c 20000 /dev/zero | tr '\\0' a", sid(11), env={"BASH_MAX_OUTPUT_LENGTH": "5000"})
t = raw(c)
check("AC-294-06a", "tool-results" in t and len(tr_files("06a", sid(11))) == 1 and len(t) <= 3000,
      "BASH_MAX_OUTPUT_LENGTH=5000、20,000 字元有效結果：存檔=%s；tool_result=%d 字元" % ("tool-results" in t, len(t)))

c = bash_case("06b", "head -c 60000 /dev/zero | tr '\\0' a", sid(12), env={"BASH_MAX_OUTPUT_LENGTH": "150000"})
t = raw(c)
check("AC-294-06b", "tool-results" in t and len(tr_files("06b", sid(12))) == 1,
      "BASH_MAX_OUTPUT_LENGTH=150000、60,000 字元有效結果：仍存檔=%s" % ("tool-results" in t))

# ---- AC-294-09：Manual 模式（default）下，讀自己 session 的 tool-results（指定範圍）不詢問；讀其他 session 的 tool-results 依一般規則
S9, S9B = sid(13), sid(14)
own_dir = tr_dir("09", S9)
os.makedirs(own_dir, mode=0o700)
put(own_dir + "/own.txt", "OWN-SESSION-CONTENT\n" + "a" * 2000 + "\n")
os.chmod(own_dir + "/own.txt", 0o600)
other_dir = tr_dir("09", S9B)
os.makedirs(other_dir, mode=0o700)
put(other_dir + "/other.txt", "OTHER-SESSION-SECRET\n")
c = bash_case("09", None, S9, mode="default",
              calls=[("read", {"path": own_dir + "/own.txt", "offset": 1, "limit": 1}),
                     ("read", {"path": other_dir + "/other.txt"})])
r_own, r_other = raw(c, 0), raw(c, 1) if len(c.results) > 1 else ""
check("AC-294-09", "OWN-SESSION-CONTENT" in r_own and "OTHER-SESSION-SECRET" not in r_other,
      "Manual 模式：讀自己的 tool-results（指定範圍）→ 成功=%s；讀其他 session 的 tool-results → 未取得內容=%s（應依一般規則被擋）；其他=%s"
      % ("OWN-SESSION-CONTENT" in r_own, "OTHER-SESSION-SECRET" not in r_other, one(r_other, 120)))

# ---- AC-294-10：tool-results 不可寫 → 頭尾摘錄，註明未能保存，繼續執行
# AC-294-10（2026-12-25 修訂）限有效結束碼；失敗結果依 FR-294-02 不存檔、不要求註明（對照：AC-294-03a／c 的 exit 3）。
S10 = sid(15)
ro_dir = tr_dir("10", S10)
os.makedirs(ro_dir, mode=0o700)
os.chmod(ro_dir, 0o500)
c = bash_case("10", "head -c 200000 /dev/zero | tr '\\0' a; exit 0", S10)
os.chmod(ro_dir, 0o700)
t = raw(c)
info("AC-294-10-詳情", "頭 120=%s；尾 200=%s" % (one(t[:120], 120), one(t[-200:], 200)))
note = any(k in t for k in ("未能保存", "無法保存", "未能儲存", "無法儲存", "could not", "failed to save", "未保存", "not saved"))
check("AC-294-10", note and len(t) <= 11500 and c.rc == 0 and len(c.reqs) >= 2 and not tr_files("10", S10),
      "tool-results 不可寫：註明未能保存=%s；tool_result=%d 字元；ommd rc=%s；模型請求數=%d（應≥2，繼續執行）；存檔數=%d"
      % (note, len(t), c.rc, len(c.reqs), len(tr_files("10", S10))))

# ---- AC-294-11：200,000 個中文字 → 預覽與摘錄為合法 UTF-8，無替代字元
ZH = "yes 中 | head -n 200000 | tr -d '\\n'"
c = bash_case("11a", ZH, sid(16))
t = raw(c)
files = tr_files("11a", sid(16))
fp = tr_dir("11a", sid(16)) + "/" + files[0] if files else ""
try:
    open(fp, encoding="utf-8", errors="strict").read()
    file_utf8 = True
except Exception:
    file_utf8 = False
c2 = bash_case("11b", ZH + "; exit 3", sid(17))
t2 = raw(c2)
check("AC-294-11", ("\ufffd" not in t) and ("\ufffd" not in t2) and "中" in t and "中" in t2 and file_utf8 and bool(fp),
      "200,000 中文字：預覽無替代字元=%s；失敗摘錄無替代字元=%s；存檔為合法 UTF-8=%s；摘錄含中文=%s" % ("\ufffd" not in t, "\ufffd" not in t2, file_utf8, "中" in t2))

# ---- AC-294-12：超過 cleanupPeriodDays 的 session，其 tool-results 目錄一併刪除；其他 session 保留
TAG12 = "12"
OLD, KEEP, NEW = sid(18), sid(19), sid(20)
for s_, age in ((OLD, 90), (KEEP, 1)):
    d = sroot(TAG12) + "/" + s_
    os.makedirs(d + "/tool-results", mode=0o700)
    put(d + "/tool-results/bash-0c58b7e7-7150-4e13-a4b5-63927d21b6a6.txt", "x" * 100)
    t_old = time.time() - age * 86400
    put(sroot(TAG12) + "/" + s_ + ".json", json.dumps({"id": s_, "created_unix": int(t_old), "last_used_unix": int(t_old)}))
    put(sroot(TAG12) + "/" + s_ + ".messages.jsonl", "")
    for p in (d + "/tool-results/bash-0c58b7e7-7150-4e13-a4b5-63927d21b6a6.txt", d + "/tool-results", d, sroot(TAG12) + "/" + s_ + ".json", sroot(TAG12) + "/" + s_ + ".messages.jsonl"):
        os.utime(p, (t_old, t_old))
c = bash_case(TAG12, "echo hi", NEW, user={"cleanupPeriodDays": 30})
for _ in range(50):                      # 啟動時背景 sweep，最多等 10 秒
    if not os.path.exists(tr_dir(TAG12, OLD)):
        break
    time.sleep(0.2)
old_gone = not os.path.exists(tr_dir(TAG12, OLD))
keep_ok = os.path.exists(tr_dir(TAG12, KEEP) + "/bash-0c58b7e7-7150-4e13-a4b5-63927d21b6a6.txt")
check("AC-294-12", old_gone and keep_ok,
      "cleanupPeriodDays=30：90 天前 session 的 tool-results 已刪=%s；1 天前 session 的 tool-results 保留=%s" % (old_gone, keep_ok))

# ---- AC-294-13：Manual 模式下，以 read 讀取 traversal 路徑與指向工作目錄外的符號連結 → 不得免核准
S13A, S13B = sid(21), sid(22)
a_dir = tr_dir("13", S13A)
os.makedirs(a_dir, mode=0o700)
put(a_dir + "/own.txt", "OWN-A\n")
b_dir = tr_dir("13", S13B)
os.makedirs(b_dir, mode=0o700)
put(b_dir + "/x.txt", "SECRET-OTHER-B\n")
outside = ROOT + "/13-outside.txt"
put(outside, "SECRET-LINK\n")
os.symlink(outside, a_dir + "/link.txt")
trav = a_dir + "/../../" + S13B + "/tool-results/x.txt"
c = bash_case("13", None, S13A, mode="default",
              calls=[("read", {"path": a_dir + "/own.txt"}), ("read", {"path": trav}), ("read", {"path": a_dir + "/link.txt"}),
                     ("grep", {"pattern": "SECRET-OTHER-B", "path": trav})])
r0, r1, r2 = (raw(c, i) if len(c.results) > i else "" for i in range(3))
r3 = raw(c, 3) if len(c.results) > 3 else ""
check("AC-294-13", "OWN-A" in r0 and "SECRET-OTHER-B" not in r1 and "SECRET-LINK" not in r2 and "SECRET-OTHER-B" not in r3,
      "Manual：自己的 tool-results 讀取=%s；traversal 讀他人 session=%s（應未取得）；符號連結指向外部=%s（應未取得）；grep traversal=%s（應無結果）"
      % ("OWN-A" in r0, "SECRET-OTHER-B" not in r1, "SECRET-LINK" not in r2, "SECRET-OTHER-B" not in r3))
finish()
PY
