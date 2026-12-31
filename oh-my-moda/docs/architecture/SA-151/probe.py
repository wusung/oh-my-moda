"""SA-169：PreToolUse defer 補測。"""
import json,os,re,subprocess,sys,threading,time,shutil
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; Q=[]; R=[]; T=[]
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            R.append(b['messages']); T.append(b['tools'])
            if Q: call=Q.pop(0)
        blk={'type':'tool_use','id':f'toolu_{len(R)}','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':f'm{len(R)}','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
def run(label,settings={},extra={},calls=(),noness=True,args=()):
    shutil.rmtree('/tmp/c',True); os.makedirs('/tmp/c/h/.claude'); os.makedirs('/tmp/c/w')
    json.dump(settings,open('/tmp/c/h/.claude/settings.json','w'))
    env={'HOME':'/tmp/c/h','PATH':'/usr/bin:/bin','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0','ENABLE_TOOL_SEARCH':'false',**({'CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1'} if noness else {}),**extra}
    Q[:]=list(calls); R.clear(); T.clear()
    r=subprocess.run([exe,'-p','go','--allowedTools','SendFeedback',*args],cwd='/tmp/c/w',env=env,capture_output=True,timeout=60,stdin=subprocess.DEVNULL,text=True)
    tool=[t for t in (T[0] if T else []) if 'eedback' in t['name']]
    print('##',label,'rc',r.returncode,'工具數',len(T[0]) if T else None,'feedback 工具:',[t['name'] for t in tool],r.stderr[:200],flush=True)
    if tool: print(json.dumps(tool[0],ensure_ascii=False)[:3000])
    for m in R[1:2]:
        for c in m[-1]['content']:
            if isinstance(c,dict) and c.get('type')=='tool_result': print('  result',json.dumps(c,ensure_ascii=False)[:500])
    d='/tmp/c/h/.claude/feedback'
    for p,_,fs in os.walk(d):
        for f in fs: print('  檔',p+'/'+f,oct(os.stat(p+'/'+f).st_mode&0o777),open(p+'/'+f,errors='replace').read()[:600])
run('預設')
run('feedbackDrafts=true',{'feedbackDrafts':True})
run('不設 NONESSENTIAL',noness=False)
run('不設 NONESSENTIAL＋feedbackDrafts=true',{'feedbackDrafts':True},noness=False)
for v in ('ask','on','off'): run(f'feedbackDrafts={v}',{'feedbackDrafts':v},noness=False)
run('呼叫不存在的 SendFeedback',calls=(('SendFeedback',{'title':'t','description':'d'}),))
os._exit(0)
