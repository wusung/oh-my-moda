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
            if res: C['full']=res[-1].get('content'); C['res']=f"err={res[-1].get('is_error',False)} {json.dumps(res[-1].get('content'),ensure_ascii=False)[:420]}"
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
def run(tag,name,inp,extra={}):
    env={'HOME':'/tmp/h','PATH':'/usr/bin:/bin','LANG':'C.UTF-8','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0','ENABLE_TOOL_SEARCH':'false',**extra}
    C.update(call=(name,inp),res=None,t0=time.time())
    r=subprocess.run([exe,'-p','go','--permission-mode','bypassPermissions',*C.get('targs',['--tools','Write,Glob,Grep,Bash'])],cwd=w,env=env,capture_output=True,timeout=60,stdin=subprocess.DEVNULL,text=True)
    print(f"{tag:14} {json.dumps(inp)[:80]} {time.time()-C['t0']:.1f}s rc={r.returncode} {C['res']} {r.stderr[:160]}",flush=True)
open(w+'/g.log','w').write(''.join(f'needle {i}\n' for i in range(600)))
os.makedirs(w+'/big'); [open(f'{w}/big/{i:04}.dat','w').close() for i in range(1100)]
C['targs']=[]; run('default-tools','Bash',{'command':'true'}); print('DEFAULT TOOLS',sorted(C['tools']))
del C['targs']; run('schema','Bash',{'command':'true'})
for n in ('Bash','Glob','Grep'): t=C['tools'][n]; print('=== SCHEMA',n); print(json.dumps(t['input_schema'],ensure_ascii=False,indent=1)); print('=== DESC',n); print(t['description'])
def tail(tag,name,inp,extra={}):
    run(tag,name,inp,extra); f=C.get('full') or ''; f=f if isinstance(f,str) else json.dumps(f); print(f'   lines={len(f.splitlines())} tail={f[-260:]!r}')
tail('grep-default','Grep',{'pattern':'needle','path':w+'/g.log','output_mode':'content'})
tail('grep-head0','Grep',{'pattern':'needle','path':w+'/g.log','output_mode':'content','head_limit':0})
tail('grep-head5','Grep',{'pattern':'needle','path':w+'/g.log','output_mode':'content','head_limit':5})
tail('grep-files-ign','Grep',{'pattern':'x'} ,{})
tail('glob-1100','Glob',{'pattern':'big/*.dat'})
for v in ('false','0','true'): tail('glob-noign-'+v,'Glob',{'pattern':'*.txt'},{'CLAUDE_CODE_GLOB_NO_IGNORE':v})
tail('glob-sort','Glob',{'pattern':'*.txt','sort':'mtime'})
tail('bash-bg-move','Bash',{'command':'sleep 6; echo done','timeout':2000})
tail('bash-max','Bash',{'command':'sleep 6; echo done','timeout':20000},{'BASH_MAX_TIMEOUT_MS':'3000','BASH_DEFAULT_TIMEOUT_MS':'1000','CLAUDE_CODE_DISABLE_BACKGROUND_TASKS':'1'})
tail('bash-default','Bash',{'command':'sleep 6; echo done'},{'BASH_DEFAULT_TIMEOUT_MS':'2000','CLAUDE_CODE_DISABLE_BACKGROUND_TASKS':'1'})
tail('bash-over-max','Bash',{'command':'echo ok','timeout':900000})
os._exit(0)
