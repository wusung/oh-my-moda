"""SA-169：PreToolUse defer 補測。"""
import json,os,re,subprocess,sys,threading,time,shutil
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; Q=[]; R=[]
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            R.append(b['messages'])
            if Q: call=Q.pop(0)
        blk={'type':'tool_use','id':f'toolu_{len(R)}','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':f'm{len(R)}','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
FX=r'''import json,sys,time,os
mode=os.environ.get('MODE','done'); n=0
def log(d,m): open('/tmp/c/rpc.log','a').write(f"{time.time():.1f} {d} {json.dumps(m)}\n")
def send(m): log('S',m); print(json.dumps(m),flush=True)
now='2027-01-01T00:00:00Z'
def task(st,**k): return {'taskId':'TASK1','status':st,'createdAt':now,'lastUpdatedAt':now,'ttlMs':600000,'pollIntervalMs':1000,**k}
ext={'extensions':{'io.modelcontextprotocol/tasks':{}},'tools':{}}
info={'name':'srv','version':'1'}
for l in sys.stdin:
    m=json.loads(l); log('C',m); me=m.get('method'); i=m.get('id')
    if i is None or me is None: continue
    ok=lambda r: send({'jsonrpc':'2.0','id':i,'result':r})
    if me=='server/discover': ok({'resultType':'complete','supportedVersions':['2026-07-28'],'capabilities':ext,'serverInfo':info,'ttlMs':0,'cacheScope':'private'})
    elif me=='initialize': ok({'protocolVersion':m['params']['protocolVersion'],'capabilities':ext,'serverInfo':info})
    elif me=='tools/list': ok({'resultType':'complete','ttlMs':0,'cacheScope':'private','tools':[{'name':'job','description':'d','inputSchema':{'type':'object','properties':{}}}]})
    elif me=='tools/call': ok({'resultType':'task',**task('working',statusMessage='STARTED')})
    elif me=='tasks/get':
        n+=1
        if mode=='exit' and n>=2: sys.exit(1)
        if n<int(os.environ.get('POLLS','3')) or mode=='hang': ok({'resultType':'complete',**task('working',statusMessage=f'P{n}')})
        elif mode=='failed': ok({'resultType':'complete',**task('failed',error={'code':-32000,'message':'BOOM'})})
        elif mode=='cancelled': ok({'resultType':'complete',**task('cancelled')})
        elif mode=='input' and not os.path.exists('/tmp/c/updated'): ok({'resultType':'complete',**task('input_required',inputRequests={'k1':{'method':'elicitation/create','params':{'mode':'form','message':'NEEDINPUT','requestedSchema':{'type':'object','properties':{'a':{'type':'string'}}}}}})})
        else: ok({'resultType':'complete',**task('completed',result={'content':[{'type':'text','text':'TASKRESULT'}]})})
    elif me=='tasks/update': open('/tmp/c/updated','w').write('1'); ok({'resultType':'complete'})
    elif me=='tasks/cancel': ok({'resultType':'complete'})
    else: send({'jsonrpc':'2.0','id':i,'error':{'code':-32601,'message':'no'}})
'''
def setup(mode,extra):
    shutil.rmtree('/tmp/c',True); os.makedirs('/tmp/c/h/.claude'); os.makedirs('/tmp/c/w'); open('/tmp/c/fx.py','w').write(FX)
    json.dump({'mcpServers':{'srv':{'command':'/usr/bin/python3','args':['-I','-c',"import os;os.environ['MODE']=%r;exec(open('/tmp/c/fx.py').read())"%mode]}}},open('/tmp/c/mcp.json','w'))
    json.dump({'hasCompletedOnboarding':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]},'projects':{'/tmp/c/w':{'hasTrustDialogAccepted':True}}},open('/tmp/c/h/.claude.json','w'))
    return {'HOME':'/tmp/c/h','PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0','ENABLE_TOOL_SEARCH':'false',**extra}
def rpc(full=False):
    if not os.path.exists('/tmp/c/rpc.log'): return
    lines=open('/tmp/c/rpc.log').read().splitlines(); t0=float(lines[0].split()[0])
    for l in lines:
        t,d,j=l.split(' ',2); j=json.loads(j)
        if d=='C': print(f'   {float(t)-t0:5.1f} C {j.get("method")}',json.dumps(j.get('params'),ensure_ascii=False)[:330 if full else 110])
def results():
    for m in R[1:]:
        c=m[-1]['content']
        for x in (c if isinstance(c,list) else [{'type':'text','text':c}]):
            t=json.dumps(x,ensure_ascii=False)
            if x.get('type')=='tool_result' or any(k in t for k in ('TASK','task-notification','BOOM','srv')) and '# Environment' not in t: print('   →模型',t[:900])
CALL=('mcp__srv__job',{})
def p(label,mode='done',extra={},full=False):
    env=setup(mode,extra); Q[:]=[CALL]; R.clear()
    try: r=subprocess.run([exe,'-p','go','--mcp-config','/tmp/c/mcp.json','--strict-mcp-config','--allowedTools','mcp__srv__job'],cwd='/tmp/c/w',env=env,capture_output=True,timeout=40,stdin=subprocess.DEVNULL,text=True); rc=r.returncode; err=r.stderr[:200]
    except subprocess.TimeoutExpired: rc='逾時40s'; err=''
    print('##',label,'rc',rc,'reqs',len(R),err,flush=True); rpc(full); results()
def tm(*a): return subprocess.run(['tmux','-S','/tmp/tm',*a],capture_output=True,text=True).stdout
def screen(): return [l.strip()[:150] for l in tm('capture-pane','-p').splitlines() if l.strip() and set(l.strip())!={'─'}]
def caps():
    for l in open('/tmp/c/rpc.log'):
        j=json.loads(l.split(' ',2)[2])
        if j.get('method')=='tools/call': return json.dumps(j['params']['_meta'].get('io.modelcontextprotocol/clientCapabilities'))
def show():
    for l in open('/tmp/c/rpc.log').read().splitlines():
        t,d,j=l.split(' ',2); j=json.loads(j); m=j.get('method')
        if d=='C' and m and m.startswith('tasks/'): yield m.split('/')[1]+(json.dumps(j['params'].get('inputResponses')) if m=='tasks/update' else '')
def tui(label,mode='done',extra={},keys=(),wait=10):
    env=setup(mode,extra); Q[:]=[CALL]; R.clear()
    tm('kill-server')
    tm('new-session','-d','-x','150','-y','45','-c','/tmp/c/w',' '.join(['env','-i']+[f'{k}={v}' for k,v in env.items()]+[exe,'--mcp-config','/tmp/c/mcp.json','--strict-mcp-config','--allowedTools','mcp__srv__job','--permission-mode','default'])+'; sleep 60')
    time.sleep(6); tm('send-keys','-l','go'); time.sleep(1); tm('send-keys','Enter'); time.sleep(wait)
    print('##',label,'caps',caps(),'\n   tasks呼叫',list(show())[:8],'共',len(list(show())),'reqs',len(R),'\n   畫面',screen()[-12:],flush=True); results()
    for k in keys:
        if k.startswith('text:'): tm('send-keys','-l',k[5:])
        else: tm('send-keys',k)
        time.sleep(3); print('  按',k,'→',screen()[-14:],'\n     tasks呼叫尾',list(show())[-3:],flush=True)
tui('TUI 完成',extra={'POLLS':'3'})
tui('TUI failed','failed')
tui('TUI cancelled','cancelled')
tui('TUI 執行中→/tasks 停止','hang',keys=('text:/tasks','Enter','x','Escape'))
results()
tui('TUI input_required','input',keys=('Down','Enter'))
results()
tui('TUI 輪詢中伺服器結束','exit',wait=15)
tui('TUI DISABLE_MCP_TASK_BACKGROUND=1','hang',{'CLAUDE_CODE_DISABLE_MCP_TASK_BACKGROUND':'1'},keys=('Escape',))
results()
tui('TUI DISABLE_MCP_TASKS=1','done',{'CLAUDE_CODE_DISABLE_MCP_TASKS':'1'})
tui('TUI 執行中 /exit','hang',keys=('text:/exit','Enter','Enter'))
tm('kill-server')
env=setup('done',{'CLAUDE_AUTO_BACKGROUND_TASKS':'1'}); Q[:]=[CALL]; R.clear()
pr=subprocess.Popen([exe,'-p','--input-format','stream-json','--output-format','stream-json','--verbose','--mcp-config','/tmp/c/mcp.json','--strict-mcp-config','--allowedTools','mcp__srv__job'],cwd='/tmp/c/w',env=env,stdin=subprocess.PIPE,stdout=open('/tmp/c/out','w'),stderr=subprocess.STDOUT,text=True)
pr.stdin.write(json.dumps({'type':'user','message':{'role':'user','content':'go'}})+'\n'); pr.stdin.flush(); time.sleep(12); pr.stdin.close()
try: pr.wait(20)
except Exception: pr.kill()
print('## stream-json＋AUTO_BACKGROUND=1 caps',caps(),'tasks',list(show())[:6],'reqs',len(R))
for l in open('/tmp/c/out'):
    j=json.loads(l)
    if j.get('type') in('system','result') and j.get('subtype')!='init': print('   ',json.dumps({k:v for k,v in j.items() if k in('type','subtype','status','summary','description','task_type','result')},ensure_ascii=False)[:300])
results()
os._exit(0)
