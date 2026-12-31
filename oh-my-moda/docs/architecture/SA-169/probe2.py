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
HOOK='''import json,sys,os
d=json.load(sys.stdin); e=d['hook_event_name']
open('/tmp/c/hook.log','a').write(json.dumps({k:d.get(k) for k in ('hook_event_name','tool_name','tool_use_id','tool_input','permission_mode','agent_id','stop_hook_active') if d.get(k) is not None})+'\\n')
c=json.load(open('/tmp/c/ctl.json')).get(e)
if c: print(json.dumps(c))
'''
def pre(v,**k): return {'hookSpecificOutput':{'hookEventName':'PreToolUse',**({'permissionDecision':v} if v else {}),**k}}
B=('Bash',{'command':'touch /tmp/c/w/ran'})
def fresh(extra_settings=None):
    shutil.rmtree('/tmp/c',True); os.makedirs('/tmp/c/h/.claude'); os.makedirs('/tmp/c/w'); os.makedirs('/tmp/c/w2')
    open('/tmp/c/hook.py','w').write(HOOK)
    h=[{'hooks':[{'type':'command','command':'/usr/bin/python3 -I /tmp/c/hook.py'}]}]
    json.dump({'hooks':{e:h for e in ('PreToolUse','Stop','SubagentStop','PermissionRequest','PostToolUse')},**(extra_settings or {})},open('/tmp/c/h/.claude/settings.json','w'))
    json.dump({'hasCompletedOnboarding':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]},'projects':{w:{'hasTrustDialogAccepted':True} for w in ('/tmp/c/w','/tmp/c/w2')}},open('/tmp/c/h/.claude.json','w'))
def env(extra={}): return {'HOME':'/tmp/c/h','PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0','ENABLE_TOOL_SEARCH':'false',**extra}
def brief(msgs):
    out=[]
    for m in msgs:
        c=m['content'] if isinstance(m['content'],list) else [{'type':'text','text':m['content']}]
        for x in c:
            t=x.get('text','')
            if t.startswith('<system-reminder>'): continue
            out.append(f"{m['role'][0]}:{x['type']}"+(f"({x.get('id')})" if x['type']=='tool_use' else f"({x.get('tool_use_id')} err={x.get('is_error')} {json.dumps(x.get('content'))[:150]})" if x['type']=='tool_result' else f"({t[:70]!r})"))
    return out
def step(label,ctl,prompt=None,calls=(),resume=None,args=(),cwd='/tmp/c/w',extra={},fmt='stream-json'):
    json.dump(ctl,open('/tmp/c/ctl.json','w')); Q[:]=list(calls); R.clear()
    if os.path.exists('/tmp/c/hook.log'): os.remove('/tmp/c/hook.log')
    a=[exe,'-p']+([prompt] if prompt else [])+['--output-format',fmt,'--verbose','--allowedTools','Bash(touch:*)']+(['--resume',resume] if resume else [])+list(args)
    r=subprocess.run(a,cwd=cwd,env=env(extra),capture_output=True,timeout=60,stdin=subprocess.DEVNULL,text=True)
    res=[]; sid=None
    for l in r.stdout.splitlines():
        try: j=json.loads(l)
        except: continue
        sid=j.get('session_id',sid)
        if j.get('type')=='result': res.append({k:(j[k][:120] if isinstance(j[k],str) else j[k]) for k in ('subtype','is_error','stop_reason','terminal_reason','num_turns','result','deferred_tool_use','errors','permission_denials') if j.get(k) not in (None,[])})
    print(f'## {label} rc={r.returncode} ran={os.path.exists("/tmp/c/w/ran")} reqs={len(R)}',flush=True)
    for x in res: print('   result',json.dumps(x,ensure_ascii=False)[:420])
    if os.path.exists('/tmp/c/hook.log'): print('   hooks',open('/tmp/c/hook.log').read().replace('\n',' | ')[:600])
    for m in R: print('   req',brief(m)[-5:])
    if r.stderr.strip(): print('   err',r.stderr.strip()[:250])
    return sid
def transcript(sid,label):
    import glob
    for f in glob.glob(f'/tmp/c/h/.claude/projects/*/{sid}.jsonl'):
        out=[]
        for l in open(f):
            j=json.loads(l); t=j.get('type')
            if t in ('user','assistant'): out+=brief([j['message']])
            elif t=='attachment': out.append('att:'+json.dumps(j['attachment'],ensure_ascii=False)[:230])
            elif t=='system': out.append('sys:'+str(j.get('subtype')))
            else: out.append(t)
        print('   transcript',label,out,flush=True)
D={'PreToolUse':pre('defer')}
def start(ctl=D,calls=(B,),**k):
    fresh(k.pop('settings',None)); return step('start',ctl,'go',calls,**k)
def multi(vals):
    fresh(); d=json.load(open('/tmp/c/h/.claude/settings.json'))
    d['hooks']['PreToolUse']=[{'hooks':[{'type':'command','command':'echo '+__import__('shlex').quote(json.dumps(pre(v)))} for v in vals]}]
    json.dump(d,open('/tmp/c/h/.claude/settings.json','w'))
    step('多 hook '+'+'.join(vals),{},'go',(B,))
for v in (('defer','ask'),('ask','defer'),('defer','allow'),('defer','deny')): multi(v)
s=start(); 
a=[exe,'-p','--resume',s,'--output-format','stream-json','--verbose']
json.dump({},open('/tmp/c/ctl.json','w')); Q.clear(); R.clear()
r=subprocess.run(a,cwd='/tmp/c/w',env=env(),capture_output=True,timeout=60,stdin=subprocess.DEVNULL,text=True)
print('## resume hook 無輸出且無 allow 規則 rc',r.returncode,'ran',os.path.exists('/tmp/c/w/ran'),[brief(m)[-2:] for m in R])
fresh(); s=step('子代理內 Bash 回 defer',{},'go',())
open('/tmp/c/hook.py','w').write(HOOK.replace("if c: print","if c and not (e=='PreToolUse' and d.get('tool_name')=='Agent'): print"))
s=step('子代理內 Bash 回 defer',D,'go',(('Agent',{'description':'d','prompt':'sub','subagent_type':'general-purpose','run_in_background':False}),B))
for m in R[-1:]:
    for x in m:
        for c in (x['content'] if isinstance(x['content'],list) else []):
            if c.get('type')=='tool_result': print('   hand-back',json.dumps(c.get('content'),ensure_ascii=False)[-600:])
import glob
for f in glob.glob('/tmp/c/h/.claude/projects/*/*/subagents/*.jsonl'):
    t=open(f).read(); print('   子代理轉錄含',[k for k in ('hook_deferred_tool','Tool result missing','defer') if k in t], re.findall(r'"content":"([^"]{0,160})","is_error"',t)[:3])
start(); 
s=start(); step('不可用＋DROP＋帶 prompt',{'PreToolUse':pre('allow')},'PROMPT2',resume=s,args=('--tools','Read'),extra={'CLAUDE_CODE_DROP_UNAVAILABLE_DEFERRED_TOOL':'1'})
os._exit(0)
