"""Disposable repository fixtures; never use the contributor's index."""
from pathlib import Path
import os, subprocess as sp, sys, tempfile

check = Path(__file__).with_name('progress.py').resolve()
env = {k:v for k,v in os.environ.items() if not k.startswith('GIT_')}
env.update(GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM='1')
with tempfile.TemporaryDirectory() as d:
    def git(*args):
        sp.run(['git', *args],check=True,cwd=d,env=env,stdout=sp.DEVNULL)
    def expect(ok,*args):
        p=sp.run([sys.executable,str(check),*args],cwd=d,env=env,capture_output=True,text=True)
        if p.returncode != (0 if ok else 1) or (not ok and 'progress:' not in p.stderr):
            raise SystemExit(f'expected {ok}: {p.returncode} {p.stderr}')
    git('init','-q','-b','main');git('config','user.name','Fixture');git('config','user.email','fixture@example.invalid')
    def stage(f,t):
        p=Path(d,f);p.parent.mkdir(exist_ok=True);p.write_text(t);git('add',f)
    log='agents/WORKLOG.md'; board='agents/BOARD.md'; readme='README.md'
    key='2026-01-01 · P0.1';line='- '+key+' — Started.\n'
    sibling='- [ ] P0.2 · ready · Other\n'
    item='### P0 · Test · active\n- [ ] P0.1 · active · Test\n'+sibling+'## Progress\n'
    entry='## '+key+' · editor · main · active\n- Work: Checked.\n- Evidence: Fixture.\n- Blockers: None.\n- Next: Review.\n'
    stage(readme,item+line);stage(board,'P0.1 editor main active next test\n');stage(log,entry);expect(True);git('commit','-qm','root')
    stage('sample.md','change'); expect(False)
    stage(board,'P0.1 editor main active next test range\n');stage(readme,item+line+line.replace('Started','Checked'));expect(False)
    stage(log,'rewrite\n'+entry);expect(False)
    stage(log,entry+entry.replace('Evidence:', 'Missing:'));expect(False)
    stage(log,entry+entry.replace('P0.1','P0.2'));expect(False)
    stage(log,entry+entry);expect(True)
    updated=item+line+line.replace('Started','Checked')
    stage(readme,updated.replace(sibling,''));expect(False)
    stage(readme,updated.replace('Test · active','Test · unknown'));expect(False)
    stage(readme,updated.replace(sibling,sibling+'- [?] P0.3 · ready · Extra\n'));expect(False)
    stage(readme,'- [Guide](guide.md)\n## Live roadmap\n'+updated);expect(True)
    stage(readme,updated);stage(board,'P0.10 editor\n');expect(False)
    stage(board,'P0.1 / P0.2 · editor\n')
    stage(log,entry+'junk\n'+entry);expect(False)
    stage(log,entry+entry+'junk\n');expect(False)
    stage(log,entry+entry);expect(True);git('commit','-qm','valid');expect(True,'0'*40,'HEAD')
    stage('sample.md','unlogged');git('commit','-qm','invalid')
    stage(board,'P0.1 editor main active next test again\n');stage(log,entry*3);stage(readme,item+line+line.replace('Started','Checked')+line.replace('Started','Retest'));git('commit','-qm','complete again')
    expect(False,'HEAD~2','HEAD');expect(True,'HEAD~1','HEAD')
    print('PASS: root, index, required files, roadmap, board, append-only, fields, key, range and hidden bad commit')
