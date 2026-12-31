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
def run(tag,name,inp,extra={}):
    env={'HOME':'/tmp/h','PATH':'/usr/bin:/bin','LANG':'C.UTF-8','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0','ENABLE_TOOL_SEARCH':'false',**extra}
    C.update(call=(name,inp),res=None,t0=time.time())
    r=subprocess.run([exe,'-p','go','--permission-mode','bypassPermissions','--tools','Write,Glob,Bash'],cwd=w,env=env,capture_output=True,timeout=60,stdin=subprocess.DEVNULL,text=True)
    print(f"{tag:14} {json.dumps(inp)[:80]} {time.time()-C['t0']:.1f}s rc={r.returncode} {C['res']} {r.stderr[:160]}",flush=True)
run('write-parent','Write',{'file_path':w+'/a/b/c.txt','content':'hi'}); print('   exists',os.path.exists(w+'/a/b/c.txt'))
for n in ('Glob','Bash'):
    print(n,'SCHEMA',json.dumps(C['tools'].get(n,{}).get('input_schema',{}).get('properties'))[:900]); 
print('TOOLS',list(C['tools']))
run('glob-default','Glob',{'pattern':'*.txt'})
run('glob-noign-f','Glob',{'pattern':'*.txt'},{'CLAUDE_CODE_GLOB_NO_IGNORE':'false'})
run('glob-150','Glob',{'pattern':'many/*.md'})
run('glob-limit','Glob',{'pattern':'many/*.md','limit':5})
run('bash-t3000','Bash',{'command':'sleep 8; echo done','timeout':3000},{'CLAUDE_CODE_DISABLE_BACKGROUND_TASKS':'1'})
run('bash-t5','Bash',{'command':'sleep 2; echo done','timeout':5},{'CLAUDE_CODE_DISABLE_BACKGROUND_TASKS':'1'})
run('bash-t20000','Bash',{'command':'sleep 8; echo done','timeout':20000},{'CLAUDE_CODE_DISABLE_BACKGROUND_TASKS':'1'})
os._exit(0)
