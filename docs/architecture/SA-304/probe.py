"""SA-304：Claude Code 的 /model、/config、/effort 選單。bwrap（斷網、隔離 HOME、假金鑰）內執行，用法見 run.sh。argv: <claude> <情境> <輸出檔>。"""
import http.server, json, os, subprocess, sys, threading, time
exe, sc, out = sys.argv[1:4]; W = '/work/proj'; H = '/work/home'; C = H + '/.claude'; KEY = 'fake-key-for-local-stub-0000'
for d in (W, C): os.makedirs(d)
log = []; note = log.append; put = lambda p, v: open(p, 'w').write(json.dumps(v)); slow = sc == 'busy'
class S(http.server.BaseHTTPRequestHandler):
    protocol_version = 'HTTP/1.1'
    def log_message(self, *a): pass
    def raw(self, b, t):
        self.send_response(200); self.send_header('content-type', t); self.send_header('content-length', str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self.raw(b'{"data":[]}', 'application/json')
    def do_POST(self):
        q = json.loads(self.rfile.read(int(self.headers.get('content-length', 0))) or b'{}')
        if 'messages' not in q or 'count_tokens' in self.path: return self.raw(b'{"input_tokens":10}', 'application/json')
        if q.get('tools'):
            note(f"請求：model={q['model']} output_config={q.get('output_config')} thinking={q.get('thinking')}")
            if slow: time.sleep(6)
        msg = {'id': 'msg_1', 'type': 'message', 'role': 'assistant', 'model': q['model'], 'content': [], 'stop_reason': None, 'stop_sequence': None, 'usage': {'input_tokens': 10, 'output_tokens': 1}}
        if not q.get('stream'): return self.raw(json.dumps({**msg, 'content': [{'type': 'text', 'text': 'ok'}], 'stop_reason': 'end_turn'}).encode(), 'application/json')
        ev = [('message_start', {'message': msg}), ('content_block_start', {'index': 0, 'content_block': {'type': 'text', 'text': ''}}), ('content_block_delta', {'index': 0, 'delta': {'type': 'text_delta', 'text': 'ANSWER'}}), ('content_block_stop', {'index': 0}), ('message_delta', {'delta': {'stop_reason': 'end_turn', 'stop_sequence': None}, 'usage': {'output_tokens': 5}}), ('message_stop', {})]
        self.raw(''.join(f'event: {k}\ndata: {json.dumps({"type": k, **v})}\n\n' for k, v in ev).encode(), 'text/event-stream')
srv = http.server.ThreadingHTTPServer(('127.0.0.1', 0), S); threading.Thread(target=srv.serve_forever, daemon=True).start()
put(H + '/.claude.json', {'hasCompletedOnboarding': True, 'theme': 'dark', 'customApiKeyResponses': {'approved': [KEY[-20:]], 'rejected': []}, 'projects': {W: {'hasTrustDialogAccepted': True}}})
put(C + '/settings.json', {'permissions': {'defaultMode': 'default'}})
if sc == 'mcpwrap': c = json.load(open(H + '/.claude.json')); c['mcpServers'] = {n: {'command': '/bin/false', 'args': []} for n in 'abc'}; put(H + '/.claude.json', c)
env = {'PATH': '/usr/bin', 'HOME': H, 'TERM': 'xterm-256color', 'LANG': 'C.UTF-8', 'ANTHROPIC_API_KEY': KEY, 'ANTHROPIC_BASE_URL': f'http://127.0.0.1:{srv.server_port}', 'CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC': '1', 'DISABLE_AUTOUPDATER': '1'}
tm = lambda *x: subprocess.run(['tmux', '-S', '/tmp/t', *x], env=env, capture_output=True, text=True).stdout
def show(t, n=34):
    s = [l.rstrip() for l in tm('capture-pane', '-p', '-t', 'p').split('\n') if l.strip() and '▔▔' not in l]
    note(f'## {t}\n' + '\n'.join(s[-n:]))
def keys(*k):
    for x in k: tm('send-keys', '-t', 'p', x); time.sleep(0.5)
def typ(s): tm('send-keys', '-t', 'p', '-l', s); time.sleep(0.6)
def cmd(s): typ(s); keys('Enter'); time.sleep(1.2)
def files(t): note(f'## 設定（{t}）settings.json={open(C + "/settings.json").read()} .claude.json 的 model／effort：' + json.dumps({k: v for k, v in json.load(open(H + '/.claude.json')).items() if 'odel' in k or 'ffort' in k or 'erbose' in k})[:500])
tm('new-session', '-d', '-s', 'p', '-x', '120', '-y', '70' if sc == 'config3' else '48', '-c', W, exe); time.sleep(5)
if sc == 'model':
    cmd('/model'); show('/model'); keys('Down', 'Down'); show('Down Down'); keys('Right'); show('Right'); keys('Escape'); show('Esc'); files('取消後')
    cmd('/model'); keys('Down', 's'); time.sleep(1); show('Down 後按 s'); files('s 後'); cmd('hi'); time.sleep(2)
    cmd('/model'); keys('Up', 'Up', 'Up', 'Up', 'Up', 'Up', 'Up', 'Up'); show('連按 8 次 Up'); keys('Down', 'Enter'); time.sleep(1); show('Enter'); files('Enter 後'); cmd('hi2'); time.sleep(2)
    cmd('/model nosuch'); time.sleep(2); show('/model nosuch'); files('nosuch 後')
elif sc == 'effort':
    cmd('/effort'); show('/effort'); keys('Right'); show('Right'); keys('Escape'); show('Esc'); files('取消後')
    cmd('/effort'); keys('Left', 's'); time.sleep(1); show('Left 後按 s'); files('s 後'); cmd('hi'); time.sleep(2)
    cmd('/effort'); keys('Left', 'Enter'); time.sleep(1); show('Left Enter'); files('Enter 後'); cmd('/effort status'); show('status'); cmd('/effort bogus'); show('bogus'); cmd('/effort high'); files('/effort high 後')
elif sc == 'config':
    cmd('/config'); show('/config'); keys('Down', 'Down'); show('Down Down'); typ('verb'); show('輸入 verb'); keys('Enter'); show('Enter'); keys('Enter'); show('再 Enter'); files('切換後'); keys('Escape'); show('Esc'); keys('Escape'); show('Esc 2'); files('關閉後')
    cmd('/config verbose=true'); show('verbose=true'); files('verbose=true'); cmd('/config nosuch=1'); show('nosuch=1'); cmd('/config verbose=maybe'); show('verbose=maybe'); cmd('/config --help'); show('--help')
elif sc == 'config2':
    cmd('/config'); keys('End'); show('End'); keys('PageDown'); show('PageDown'); keys('Up'); show('Up'); keys('Tab'); show('Tab'); keys('C-c'); show('Ctrl+C'); typ('x'); show('打字')
elif sc == 'busy':
    cmd('hello'); cmd('/model'); show('回應中輸入 /model'); time.sleep(7); show('回應結束後'); keys('Escape'); cmd('/config'); show('/config')
elif sc == 'wrap':
    cmd('/model'); keys('Up'); show('/model 在第一項按 Up'); keys('Down'); show('再按 Down'); typ('4'); time.sleep(1); show('按數字 4'); files('數字後'); keys('Escape')
    cmd('/model'); keys('C-p'); show('Ctrl+P'); keys('C-c'); show('Ctrl+C'); files('Ctrl+C 後'); cmd('/model haiku'); show('/model haiku'); cmd('/model default'); show('/model default'); files('default 後')
elif sc == 'mcpwrap':
    cmd('/mcp'); show('/mcp'); keys('Up'); show('第一項按 Up'); keys('C-c'); show('Ctrl+C'); keys('Escape', 'Escape')
    cmd('/mcp disable b'); show('disable b'); note('## .claude.json 專案：' + json.dumps(json.load(open(H + '/.claude.json'))['projects'][W])[:900]); cmd('/mcp disable nosuch'); show('disable nosuch'); cmd('/mcp'); show('/mcp'); keys('Down', 'Enter'); show('停用的伺服器')
elif sc == 'config3':
    cmd('/config --help'); show('--help', 60); cmd('/config'); keys(*['Down'] * 40); show('捲到底', 60); keys('Escape', 'Escape'); cmd('/config editor=vim turnDuration=false permissionMode=plan autoCompact=false'); show('多個 key'); files('多個 key 後'); cmd('/config turnDuration=true nosuch=1'); show('一個有效一個無效'); files('之後')
ver = subprocess.run([exe, '--version'], env=env, capture_output=True, text=True).stdout.split(' ')[0]
open(out, 'w').write(f'情境 {sc}，Claude Code {ver}\n' + '\n'.join(log).replace(KEY, '<假金鑰>') + '\n'); tm('kill-server'); os._exit(0)
