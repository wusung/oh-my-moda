"""D-392：Glob 是否遞迴、列目錄、受 deny Read／沙箱 denyRead 限制。-p，--tools Glob,Bash。"""
import json,os,subprocess,sys,threading
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; C={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length'])))
        call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            res=[x for m in b['messages'] if isinstance(m['content'],list) for x in m['content'] if x.get('type')=='tool_result']
            if res: C['res']=f"err={res[-1].get('is_error',False)} {json.dumps(res[-1].get('content'))[:330]}"
            else: call=C['call']
        blk={'type':'tool_use','id':'t1','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ok'}
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
w='/tmp/w'; os.makedirs(w+'/sub/deep'); os.makedirs(w+'/d.txt'); os.makedirs('/tmp/h/.claude')
subprocess.run(['/usr/bin/git','init','-q',w])
for f in ('a.txt','.hidden.txt','sub/b.txt','sub/deep/c.txt','d.txt/e.md'): open(f'{w}/{f}','w').write('x\n')
def run(tag,pattern,settings={},call=None,extra={}):
    json.dump(settings,open('/tmp/h/.claude/settings.json','w'))
    C.update(call=call or ('Glob',dict(pattern=pattern,**extra)),res=None)
    env={'HOME':'/tmp/h','PATH':'/usr/bin:/bin','LANG':'C.UTF-8','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0','ENABLE_TOOL_SEARCH':'false'}
    r=subprocess.run([exe,'-p','go','--tools','Glob,Bash'],cwd=w,env=env,capture_output=True,text=True,timeout=40,stdin=subprocess.DEVNULL)
    print(f"{tag:12} {pattern!r:14} {extra or ''} rc={r.returncode} {C['res']} {r.stderr.strip()[:200]}",flush=True)
SB={'sandbox':{'enabled':True,'filesystem':{'denyRead':['./sub','/tmp/w/sub','/tmp/w/a.txt']}}}
for p in ('*.txt','**/*.txt','sub/*.txt','d*','*','**/sub'): run('plain',p)
for tag,st in (('deny-dir',{'permissions':{'deny':['Read(sub/**)']}}),('deny-file',{'permissions':{'deny':['Read(./a.txt)']}}),('sandbox',SB)):
    run(tag,'*.txt',st); run(tag,'**/*.txt',st)
    run(tag,'*.txt',st,extra={'path':w+'/sub'})
run('sandbox-ctl-bash','cat',SB,call=('Bash',{'command':'cat sub/b.txt'}))
run('plain-ctl-bash','cat',{},call=('Bash',{'command':'cat sub/b.txt'}))
os._exit(0)
