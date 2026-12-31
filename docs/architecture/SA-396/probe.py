"""SA-396：Claude Code 輸入列在折行邊界的行為。在 bwrap（斷網、隔離 HOME、假金鑰）內執行，用法見 run.sh。
每個情境啟動一次 CC，不送出訊息；記錄每次按鍵後的輸入列與游標（`|`）。argv: <claude> <情境> <輸出檔>"""
import codecs, fcntl, json, os, pty, select, struct, subprocess, sys, termios, time
sys.path.insert(0, '/site')
import pyte
exe, sc, out = sys.argv[1:4]
L, R, U, DN, HOME, END = '\x1b[D', '\x1b[C', '\x1b[A', '\x1b[B', '\x1b[H', '\x1b[F'
A, E, CU, CK = '\x01', '\x05', '\x15', '\x0b'
SOLID = 'abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ'
WORDS = 'aaaa bbbb cccc dddd eeee ffff gggg hhhh'
paste = lambda t: '\x1b[200~' + t + '\x1b[201~'
S = {  # 寬, 高, [按鍵]
 'home-repeat': (30, 24, [SOLID, HOME, HOME, HOME, HOME]),
 'end-repeat': (30, 24, [SOLID, A, END, END, END, 'X']),
 'end-then-left-right': (30, 24, [SOLID, A, END, L, R, R]),
 'ctrl-u-soft': (30, 24, [SOLID, CU, CU, CU, CU]),
 'ctrl-u-at-soft-start': (30, 24, [SOLID, HOME, CU, 'X']),
 'ctrl-k-soft': (30, 24, [SOLID, A, CK, CK, CK]),
 'ctrl-k-at-soft-end': (30, 24, [SOLID, A, END, CK, 'X']),
 'words-home-end': (30, 24, [WORDS, HOME, HOME, A, END, END, CK]),
 'updown-soft': (30, 24, [SOLID, U, U, U, DN, DN, DN]),
 'updown-column': (40, 24, [paste('abcdefgh\nab\nabcdefgh'), L, L, U, U, DN, DN]),
 'updown-wide': (40, 24, [paste('a你好嗎\nabcd\nabcd'), L, U, U, 'X']),
 'esc-then-b': (60, 24, ['foo bar', '\x1b', 'b']),
 'alt-unknown': (60, 24, ['foo bar', '\x1bc', '\x1bq']),
 'scroll': (40, 24, [paste('1\n2\n3')] + [paste('\nx%d\ny%d' % (i, i)) for i in range(5)] + [U] * 9 + [DN] * 4),
 'full-row': (30, 24, [SOLID[:25], '1', '2', '3', '4']),
 'home-end-hard': (40, 24, [paste('abc\ndef\nghi'), HOME, HOME, HOME, END, END, END]),
 'ctrl-k-words': (30, 24, [WORDS, A, END, CK]),
 'ctrl-u-words': (30, 24, [WORDS, HOME, CU]),
 'ctrl-k-hard': (40, 24, [paste('abc\ndef\nghi'), HOME, HOME, HOME, CK, CK, CK]),
 'spaces-at-edge': (30, 24, [SOLID[:26], ' ', ' ', 'z', L, L, L]),
 'word-wrap-cjk': (30, 24, ['ab 你好嗎你好嗎你好嗎你好嗎你好嗎', HOME, END]),
 'placeholder-wrap': (30, 24, ['hello ', paste('\n'.join('line%d' % i for i in range(12))), ' tail', L * 5, L, 'X', HOME, END]),
 'short-paste-bs': (60, 24, [paste('ab\ncd'), '\x7f', L, 'X']),
}
cols, rows, keys = S[sc]
h = '/work/home'; os.makedirs(h + '/w'); os.makedirs(h + '/.claude')
key = 'sk-ant-fake-000000000000'
json.dump({'hasCompletedOnboarding': True, 'theme': 'dark', 'lastOnboardingVersion': '9.9.9',
  'customApiKeyResponses': {'approved': [key[-20:]], 'rejected': []},
  'projects': {h + '/w': {'hasTrustDialogAccepted': True, 'hasCompletedProjectOnboarding': True}}}, open(h + '/.claude/.claude.json', 'w'))
env = {'HOME': h, 'PATH': '/usr/bin:/bin', 'TERM': 'xterm-256color', 'LANG': 'C.UTF-8', 'CLAUDE_CONFIG_DIR': h + '/.claude',
  'ANTHROPIC_BASE_URL': 'http://127.0.0.1:9', 'ANTHROPIC_API_KEY': key, 'CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC': '1',
  'DISABLE_AUTOUPDATER': '1', 'CLAUDE_CODE_MAX_RETRIES': '0'}
a, b = pty.openpty(); fcntl.ioctl(b, termios.TIOCSWINSZ, struct.pack('HHHH', rows, cols, 0, 0))
p = subprocess.Popen([exe], cwd=h + '/w', env=env, stdin=b, stdout=b, stderr=b, start_new_session=True); os.close(b)
sn = pyte.Screen(cols, rows); st = pyte.Stream(sn); dec = codecs.getincrementaldecoder('utf8')('replace')
def pump(sec, quiet):
    end = last = time.time(); end += sec
    while time.time() < end and time.time() - last < quiet:
        if select.select([a], [], [], 0.05)[0]:
            try: d = os.read(a, 65536)
            except OSError: return
            st.feed(dec.decode(d)); last = time.time()
            if b'\x1b[c' in d: os.write(a, b'\x1b[?62c')
log = open(out, 'w')
def shot(name):
    div = [i for i, l in enumerate(sn.display) if l.strip() and set(l.strip()) == {'─'}]
    lo, hi = (div[-2] + 1, div[-1]) if len(div) > 1 else (0, rows)
    log.write(f'--- {name}  cursor=({sn.cursor.y - lo},{sn.cursor.x}) hidden={sn.cursor.hidden}\n')
    for y in range(lo, hi):
        rev = [x for x in range(cols) if sn.buffer[y][x].reverse]
        log.write(f'{sn.display[y].rstrip()}{"   <反白欄 %s>" % rev if rev else ""}\n')
pump(15, 1.5); shot('啟動')
for k in keys: os.write(a, k.encode()); pump(3, 0.35); shot(repr(k))
p.kill(); log.close(); os._exit(0)
