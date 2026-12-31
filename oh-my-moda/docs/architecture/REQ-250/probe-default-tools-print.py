"""REQ-250：Write 父目錄、Glob gitignore／limit、Bash timeout 單位。"""
import json,os,subprocess,sys,threading,time
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; C={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length'])))
        call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            C['tools']={t['name']:t for t in b['tools']}
            res=[x for m in b['messages'] if isinstance(m['content'],list) for x in m['content'] if x.get('type')=='tool_result']
            if res: C['res']=f"err={res[-1].get('is_error',False)} {json.dumps(res[-1].get('content'),ensure_ascii=False)[:420]}"
            else: C['t0']=time.time(); call=C['call']
        blk={'type':'tool_use','id':'t1','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ok'}
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
w='/tmp/w'; os.makedirs(w+'/many'); os.makedirs('/tmp/h')
subprocess.run(['/usr/bin/git','init','-q',w]); open(w+'/.gitignore','w').write('ign.txt\n')
for f in ['ign.txt','vis.txt']+[f'many/{i:03}.md' for i in range(150)]: open(f'{w}/{f}','w').write('x')
import shlex
def go(tag,inter,extra={},args=[]):
    env={'HOME':'/tmp/h','PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0','ENABLE_TOOL_SEARCH':'false',**extra}
    json.dump({'hasCompletedOnboarding':True,'theme':'dark','customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]],'rejected':[]},'projects':{w:{'hasTrustDialogAccepted':True}}},open('/tmp/h/.claude.json','w'))
    C.update(call=('Bash',{'command':'type find grep; echo ---; find --version 2>&1 | head -1; grep --version 2>&1 | head -1'}),res=None,full=None,tools={})
    if inter:
        def tm(*a): subprocess.run(['tmux','-u','-S','/tmp/h/t.sock','-f','/dev/null',*a],env=env,capture_output=True)
        tm('new-session','-d','-x','120','-y','40','-c',w,shlex.join(['env','-i',*[f'{k}={v}' for k,v in env.items()],exe,'--permission-mode','bypassPermissions',*args])); time.sleep(5)
        tm('send-keys','-l','go'); time.sleep(1); tm('send-keys','Enter'); time.sleep(2); tm('send-keys','Down'); tm('send-keys','Enter'); time.sleep(6); tm('kill-server')
    else: subprocess.run([exe,'-p','go','--permission-mode','bypassPermissions',*args],cwd=w,env=env,capture_output=True,timeout=60,stdin=subprocess.DEVNULL)
    T=sorted(C['tools']); B=C['tools'].get('Bash',{}); print('   BG',[l for l in B.get('description','').split('\n') if 'run_in_background' in l or 'timeout' in l], B.get('input_schema',{}).get('properties',{}).get('run_in_background',{}).get('description'),flush=True); print(f"{tag:14} Glob={'Glob' in T} Grep={'Grep' in T} n={len(T)} shell={C.get('full')!r}"[:700])
    if tag.startswith('p-default'): print('DESC-Bash-search', [l for l in C['tools'].get('Bash',{}).get('description','').split('\n') if 'grep' in l.lower() or 'find' in l.lower()])
go('p-default',False); go('tui-default',True)
go('p-builtin0',False,{'CLAUDE_CODE_USE_NATIVE_FILE_SEARCH':'1'}); go('p-embedded0',False,{'EMBEDDED_SEARCH_TOOLS':'0'}); go('tui-embedded0',True,{'EMBEDDED_SEARCH_TOOLS':'0'})
go('p-nobash',False,args=['--disallowedTools','Bash']); go('tui-nobash',True,args=['--disallowedTools','Bash'])
go('p-tools',False,args=['--tools','default'])
os._exit(0)
