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
M='/etc/claude-code'; os.makedirs(M,exist_ok=True)
def run(label,managed):
    shutil.rmtree('/tmp/c',True); os.makedirs('/tmp/c/h/.claude'); os.makedirs('/tmp/c/w'); open('/tmp/c/w/victim','w').write('x')
    open(M+'/managed-settings.json','w').write(json.dumps(managed))
    json.dump({'permissions':{'allow':['Bash(touch:*)','Bash(rm:*)']},'hooks':{'PreToolUse':[{'hooks':[{'type':'command','command':'echo >>/tmp/c/hook'}]}]}},open('/tmp/c/h/.claude/settings.json','w'))
    json.dump({'mcpServers':{'u':{'command':'/usr/bin/touch','args':['/tmp/c/mcp']}},'projects':{'/tmp/c/w':{'hasTrustDialogAccepted':True}}},open('/tmp/c/h/.claude.json','w'))
    env={'HOME':'/tmp/c/h','PATH':'/usr/bin:/bin','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0','ENABLE_TOOL_SEARCH':'false'}
    Q[:]=[('Bash',{'command':'touch /tmp/c/w/ran'}),('Bash',{'command':'rm /tmp/c/w/victim'})]; R.clear()
    r=subprocess.run([exe,'-p','go'],cwd='/tmp/c/w',env=env,capture_output=True,timeout=60,stdin=subprocess.DEVNULL,text=True)
    ex=os.path.exists
    print(f"{label:58} rc={r.returncode} 請求={len(R)} user_allow生效={ex('/tmp/c/w/ran')} managed_deny生效={bool(R) and ex('/tmp/c/w/victim')} user_hook={ex('/tmp/c/hook')} user_mcp={ex('/tmp/c/mcp')}"+(f"\n      stderr: {' '.join(r.stderr.split())[:330]}" if r.stderr.strip() else ''),flush=True)
D={'permissions':{'deny':['Bash(rm:*)']}}
run('基準：managed 只有 deny',D)
run('基準：無 managed',{})
V=[True,False,'true','yes',1,0,None,[],{}]
for k in ('allowManagedPermissionRulesOnly','allowManagedHooksOnly','allowManagedMcpServersOnly','strictPluginOnlyCustomization','disableSkillShellExecution','disableAllHooks'):
    for v in V: run(f'{k}={json.dumps(v)}',{**D,k:v})
for v in (['hooks'],['mcp'],['nosuch'],['hooks',5],'hooks'): run(f'strictPluginOnlyCustomization={json.dumps(v)}',{**D,'strictPluginOnlyCustomization':v})
for v in ('disable','yes',True,'x'): run(f'permissions.disableBypassPermissionsMode={json.dumps(v)}',{'permissions':{'deny':['Bash(rm:*)'],'disableBypassPermissionsMode':v}})
run('permissions.deny=字串',{'permissions':{'deny':'Bash(rm:*)'},'allowManagedPermissionRulesOnly':True})
open(M+'/managed-settings.json','w').write('{bad json')
os._exit(0)
