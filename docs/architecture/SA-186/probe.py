"""SA-186：Claude Code 的語言伺服器行為。在 bwrap（斷網、隔離 HOME、假金鑰）內執行，用法見 run.sh。argv: <claude> <情境> <輸出檔>。"""
import http.server, json, os, re, subprocess, sys, threading, time, signal
exe, sc, out = sys.argv[1:4]; W = '/work/proj'; H = '/work/home'; C = H + '/.claude'; P = '/work/plug'; KEY = 'fake-key-for-local-stub-0000'
for d in (W, C, P + '/.claude-plugin', '/work/secret'): os.makedirs(d)
log = []; note = lambda s: log.append(s); put = lambda p, v: open(p, 'w').write(v if isinstance(v, str) else json.dumps(v)); seen = set(); t0 = time.time(); schema = [False]
steps = []
class S(http.server.BaseHTTPRequestHandler):
    protocol_version = 'HTTP/1.1'
    def log_message(self, *a): pass
    def raw(self, b, t):
        self.send_response(200); self.send_header('content-type', t); self.send_header('content-length', str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self.raw(b'{"data":[]}', 'application/json')
    def do_POST(self):
        q = json.loads(self.rfile.read(int(self.headers.get('content-length', 0))) or b'{}')
        if 'messages' not in q or 'count_tokens' in self.path: return self.raw(b'{"input_tokens":10}', 'application/json')
        ms = q['messages']; first = json.dumps(ms[0]); names = [t['name'] for t in q.get('tools', [])]; child = 'CHILDGO' in first and 'MAINGO' not in first
        content = [{'type': 'text', 'text': 'side'}]
        if names and ('MAINGO' in first or child):
            if not schema[0]:
                schema[0] = True; note(f'{len(names)} 個工具；有 LSP：{"LSP" in names}；ToolSearch：{"ToolSearch" in names}')
                for t in q['tools']:
                    if t['name'] == 'LSP': note('LSP 工具：' + json.dumps(t, ensure_ascii=False))
            for m in ms:
                for b in (m['content'] if isinstance(m['content'], list) else [{'type': 'text', 'text': m['content']}]):
                    if b['type'] == 'tool_result' and b['tool_use_id'] not in seen:
                        seen.add(b['tool_use_id']); note(f"+{time.time()-t0:.1f}s 結果 {b['tool_use_id'][:22]} error={b.get('is_error', False)}: " + json.dumps(b['content'], ensure_ascii=False)[:1100])
                    t = b.get('text') or ''
                    if ('diagnostic' in t or 'LSP' in t) and hash(t) not in seen: seen.add(hash(t)); note(f'+{time.time()-t0:.1f}s 附加文字（{m["role"]}）：' + t[:2600] + (f'…共 {len(t)} 字' if len(t) > 2600 else ''))
            n = sum(1 for m in ms if m['role'] == 'assistant'); seq = child_steps if child else steps
            if n < len(seq):
                if isinstance(seq[n], (int, float)): time.sleep(seq[n]); content = [{'type': 'tool_use', 'id': f'toolu_wait{n}_{child}', 'name': 'Bash', 'input': {'command': 'true', 'description': 'x'}}]
                else: content = [{'type': 'tool_use', 'id': f'toolu_{"c" if child else "m"}{n}_{seq[n][0]}_{seq[n][1].get("operation", "")}', 'name': seq[n][0], 'input': seq[n][1]}]
            else: content = [{'type': 'text', 'text': 'ALLDONE'}]
        stop = 'tool_use' if content[0]['type'] == 'tool_use' else 'end_turn'
        msg = {'id': f'msg_{time.time_ns()}', 'type': 'message', 'role': 'assistant', 'model': q['model'], 'content': [], 'stop_reason': None, 'stop_sequence': None, 'usage': {'input_tokens': 10, 'output_tokens': 1}}
        if not q.get('stream'): return self.raw(json.dumps({**msg, 'content': content, 'stop_reason': stop}).encode(), 'application/json')
        ev = [('message_start', {'message': msg})]
        for i, b in enumerate(content):
            blk, d = ({'type': 'text', 'text': ''}, {'type': 'text_delta', 'text': b['text']}) if b['type'] == 'text' else ({**b, 'input': {}}, {'type': 'input_json_delta', 'partial_json': json.dumps(b['input'])})
            ev += [('content_block_start', {'index': i, 'content_block': blk}), ('content_block_delta', {'index': i, 'delta': d}), ('content_block_stop', {'index': i})]
        ev += [('message_delta', {'delta': {'stop_reason': stop, 'stop_sequence': None}, 'usage': {'output_tokens': 5}}), ('message_stop', {})]
        self.raw(''.join(f'event: {k}\ndata: {json.dumps({"type": k, **v})}\n\n' for k, v in ev).encode(), 'text/event-stream')
srv = http.server.ThreadingHTTPServer(('127.0.0.1', 0), S); threading.Thread(target=srv.serve_forever, daemon=True).start()
trusted = sc not in ('untrusted', 'untrusted_tui')
put(H + '/.claude.json', {'hasCompletedOnboarding': True, 'theme': 'dark', 'customApiKeyResponses': {'approved': [KEY[-20:]], 'rejected': []}, 'projects': {W: {'hasTrustDialogAccepted': True}} if trusted else {}})
settings = {'permissions': {'allow': ['Bash', 'Read', 'Write', 'Edit'], 'deny': [f'Read(/{W}/denied.foo)']}}
srvcfg = {'command': 'python3', 'args': ['/fake_lsp.py', '--root', '${CLAUDE_PLUGIN_ROOT}'], 'extensionToLanguage': {'.foo': 'foo'}, 'env': {'EXTRA': 'x${HOME}'}}
fake = {'crash_def': 'crash_def', 'crash_always': 'crash_always', 'slow': 'slow_def', 'many': 'many', 'nodie': 'nodie', 'slow_init': 'slow_init'}.get(sc)
if fake: srvcfg['env']['FAKE'] = fake
if sc == 'slow': srvcfg['requestTimeout'] = 1500
if sc == 'settings': settings['lspServers'] = {'fake': srvcfg}; put(W + '/.lsp.json', {'fake': srvcfg})
put(C + '/settings.json', settings); put(P + '/.claude-plugin/plugin.json', {'name': 'fakelsp', 'version': '1.0.0'}); put(P + '/.lsp.json', {'fake': srvcfg})
put(W + '/a.foo', 'let foo = 1\nold WARN\n'); put(W + '/b.foo', 'x\n'); put(W + '/denied.foo', 'd\n'); put('/work/secret/s.foo', 's\n'); put(W + '/n.txt', 'n\n')
lsp = lambda op, f=W + '/a.foo', **k: ['LSP', {'operation': op, 'filePath': f, 'line': 1, 'character': 5, **k}]
ed = lambda f, a, b: ['Edit', {'file_path': f'{W}/{f}', 'old_string': a, 'new_string': b}]; rd = lambda f: ['Read', {'file_path': f'{W}/{f}'}]; child_steps = []
steps = {'nav': [lsp(o) for o in ('goToDefinition', 'findReferences', 'hover', 'documentSymbol', 'goToImplementation', 'prepareCallHierarchy', 'incomingCalls', 'outgoingCalls')] + [lsp('workspaceSymbol', query='sym'), lsp('hover', W + '/n.txt'), lsp('hover', W + '/denied.foo'), lsp('hover', '/work/secret/s.foo'), lsp('hover', W + '/none.foo')],
  'diag': [rd('a.foo'), ed('a.foo', 'let foo = 1', 'let BAD = 1\nHINT'), 2, 2, ed('a.foo', 'HINT', 'HINT2'), 2, ed('a.foo', 'BAD', 'ok'), 2, ['Write', {'file_path': W + '/new.foo', 'content': 'BAD\nWARN\n'}], ['Bash', {'command': 'sleep 1', 'description': 'x'}], 1],
  'many': [rd('a.foo'), ed('a.foo', 'let foo = 1', 'BAD\nBAD'), 2, 1], 'crash_def': [lsp('goToDefinition')] * 6, 'crash_always': [lsp('hover'), 1, lsp('hover'), 1, lsp('hover'), lsp('hover'), lsp('hover')], 'slow': [lsp('goToDefinition'), lsp('hover')], 'slow_init': [lsp('hover')],
  'nodie': [lsp('hover')], 'untrusted': [lsp('hover')], 'untrusted_tui': [lsp('hover')], 'settings': [lsp('hover')], 'safe': [lsp('hover')], 'bare': [lsp('hover')], 'idle': [], 'plan': [lsp('hover'), lsp('hover', '/work/secret/s.foo')], 'sigkill': [lsp('hover'), ['Bash', {'command': 'sleep 30', 'description': 'x'}]],
  'stale': [lsp('hover'), ['Bash', {'command': "printf 'BAD by bash\\n' > /work/proj/a.foo", 'description': 'x'}], lsp('hover'), 1, ['Bash', {'command': 'rm /work/proj/b.foo', 'description': 'x'}], lsp('hover', W + '/b.foo')],
  'ignored': [['Bash', {'command': 'cd /work/proj && git init -q . 2>&1; echo a.foo > .gitignore', 'description': 'x'}], lsp('goToDefinition', W + '/b.foo'), lsp('findReferences', W + '/b.foo')],
  'agent': [['Agent', {'description': 'd', 'subagent_type': 'general-purpose', 'prompt': 'CHILDGO', 'run_in_background': False}], 2]}[sc]
if sc == 'agent': child_steps = [lsp('hover'), rd('a.foo'), ed('a.foo', 'let foo = 1', 'let BAD = 1'), 2]
env = {'PATH': '/usr/bin', 'HOME': H, 'TERM': 'xterm-256color', 'LANG': 'C.UTF-8', 'ANTHROPIC_API_KEY': KEY, 'MY_SECRET_TOKEN': 'dummy', 'ANTHROPIC_BASE_URL': f'http://127.0.0.1:{srv.server_port}', 'CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC': '1', 'DISABLE_AUTOUPDATER': '1', 'LSP_LOG': '/work/lsp.log', 'ENABLE_TOOL_SEARCH': 'false'}
a = [exe, '-p', 'MAINGO', '--output-format', 'json'] + ([] if sc == 'settings' else ['--plugin-dir', P]) + {'safe': ['--safe-mode'], 'bare': ['--bare'], 'plan': ['--permission-mode', 'plan']}.get(sc, [])
def ps(): return subprocess.run('ps -eo pid,ppid,args | grep "[p]ython3 /fake_lsp" | grep -v bwrap', shell=True, capture_output=True, text=True).stdout.strip()
if sc == 'untrusted_tui' or sc == 'idle':
    tm = lambda *x: subprocess.run(['tmux', '-S', '/tmp/t', *x], env=env, capture_output=True, text=True).stdout
    tm('new-session', '-d', '-s', 'p', '-x', '130', '-y', '40', '-c', W, exe, '--plugin-dir', P); time.sleep(6); note('畫面：\n' + '\n'.join(l for l in tm('capture-pane', '-p', '-t', 'p').split('\n') if l.strip())[-1500:]); note('伺服器行程（尚未送出訊息）：' + (ps() or '沒有')); tm('kill-server')
else:
    p = subprocess.Popen(a, env=env, cwd=W, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    if sc == 'sigkill': time.sleep(9); note('SIGKILL 之前：' + ps()); p.kill()
    try: o, e = p.communicate(timeout=100)
    except subprocess.TimeoutExpired: p.kill(); o, e = p.communicate(); note('!! 逾時')
    note(f'+{time.time()-t0:.1f}s rc={p.returncode} result={o[:0]}{(json.loads(o).get("result") if o.startswith("{") else o)!r} err={e[:600]!r}'); time.sleep(1.5); note('結束後 1.5 秒的伺服器行程：' + (ps() or '沒有'))
note('=== 伺服器紀錄\n' + (open('/work/lsp.log').read()[:9000] if os.path.exists('/work/lsp.log') else '（沒有啟動）'))
ver = subprocess.run([exe, '--version'], env=env, capture_output=True, text=True).stdout.split(' ')[0]
open(out, 'w').write(f'情境 {sc}，Claude Code {ver}\n' + '\n'.join(log).replace(KEY, '<假金鑰>') + '\n'); os._exit(0)
