"""PROPOSED: exact PB9 singleton runner; no default policy or execution authority.

B1 must bind this program, compiled source/artifact, explicit finite policy,
accepted peer account and both live slot leases in its own dispatch. This
program never acquires/releases another caller's slots and never runs Lean,
cargo, full G2 DOM or normalization. Test/runner evidence grants no approval.
"""
import argparse
import ctypes as C
from ctypes import wintypes as W
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import threading
import time

HELPER = Path(r'C:\Users\grego\mods\loom-build-slot\slot.py')
HELPER_SHA = 'b26e865bdb10fec6370e3638d44248e07975dca6721fcc11ef40245dffffaf34'
CASES = {
    'g3::tests::pb9_layout_and_peak_plan': ('T0',False),
    'g3::tests::pb9_b0_t0_metadata_exact_one_short_and_sticky_cleanup': ('T0',False),
    'g3::tests::pb9_b0_single_metadata_oracle_is_separate_from_full_g2': ('T0',False),
    'g3::tests::pb9_authentic_t0_retention': ('T0',False),
    'g3::tests::pb9_authentic_t0_and_s_custody': ('S',True),
    'g3::tests::pb9_b0_s_metadata_query_receipt_smoke': ('S',True),
    'g3::tests::pb9_authentic_d_reference_audit': ('D',True),
}


def canonical(value):
    return json.dumps(value,sort_keys=True,separators=(',',':'),ensure_ascii=True,allow_nan=False).encode('utf-8')


def sha(path):
    h = hashlib.sha256()
    with Path(path).open('rb') as f:
        for chunk in iter(lambda:f.read(1024*1024),b''): h.update(chunk)
    return h.hexdigest()


def pinned(record):
    p = Path(record['path'])
    if not p.is_absolute() or not p.is_file() or p.is_symlink(): raise ValueError('absolute regular input required')
    stat = p.stat()
    if stat.st_nlink != 1 or getattr(stat,'st_file_attributes',0) & 1024: raise ValueError('input link/reparse refused')
    if 'bytes' in record and stat.st_size != record['bytes']: raise ValueError('input length drift')
    if sha(p) != record['sha256']: raise ValueError('input digest drift')
    after = p.stat()
    if (stat.st_size,stat.st_mtime_ns) != (after.st_size,after.st_mtime_ns): raise ValueError('input changed during hash')
    return p


def source_bookend(policy):
    inventory = json.loads(pinned(policy['source_inventory']).read_bytes())['files']
    root = Path(policy['source_root']).resolve(strict=True)
    if not root.is_absolute() or root.name.lower() == 'loom-release-repair': raise ValueError('isolated source required')
    if {p.relative_to(root).as_posix() for p in root.rglob('*') if p.is_file()} != set(inventory): raise ValueError('source inventory not all-and-only')
    for rel,want in inventory.items():
        p = Path(rel)
        if p.is_absolute() or p.drive or '..' in p.parts: raise ValueError('source member escape')
        path = (root / p).resolve(strict=True)
        if not path.is_relative_to(root) or sha(path) != want: raise ValueError('source member drift')
    marker = json.loads(pinned(policy['build_marker']).read_bytes())
    if marker['source_sha256'] != hashlib.sha256(canonical(inventory)).hexdigest(): raise ValueError('build/source mismatch')
    if Path(marker['cwd']).resolve() != root: raise ValueError('build cwd mismatch')
    return root


def validate(policy):
    if policy.get('schema') != 'loom.pb9.singleton-policy.v1': raise ValueError('unknown policy')
    selector = policy['selector']
    if selector not in CASES: raise ValueError('unsupported case')
    population,ignored = CASES[selector]
    if policy['population'] != population or policy['expected_ignored'] is not ignored: raise ValueError('case/profile mismatch')
    for name in ['timeout_seconds','stdout_bytes','stderr_bytes','minimum_commit_headroom','minimum_disk_free']:
        if type(policy.get(name)) is not int or policy[name] <= 0: raise ValueError('finite positive policy operand required: '+name)
    if policy['timeout_seconds'] > (900 if population == 'T0' else 2700): raise ValueError('scheduling maximum exceeded')
    if max(policy['stdout_bytes'],policy['stderr_bytes']) > 16*1024*1024: raise ValueError('runner log bound exceeded')
    # These operands must be supplied by B1, never inferred from this program.
    pinned(policy['executable']); root = source_bookend(policy); pinned(policy['fixture'])
    for field,reviewer in [('accepted_source','Codex N'),('accepted_account','Codex B')]:
        accepted = json.loads(pinned(policy[field]).read_bytes())
        if accepted.get('reviewer') != reviewer or accepted.get('required_findings_open') != 0: raise ValueError('independent peer disposition missing')
        if accepted.get('source_inventory_sha256') != policy['source_inventory']['sha256']: raise ValueError('account subject mismatch')
        if selector not in accepted.get('permitted_selectors',[]): raise ValueError('case absent from accepted account')
    return root


def verify_leases(policy, private_lease):
    if sha(HELPER) != HELPER_SHA: raise ValueError('slot helper drift')
    leases = json.loads(Path(private_lease).read_bytes())
    proc = subprocess.Popen([sys.executable,'-B',str(HELPER),'status','--json'],stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    while True:
        try: out,err = proc.communicate(timeout=30); break
        except subprocess.TimeoutExpired: print('SOURCE: slot status helper pending; waiting without kill',flush=True)
    if proc.returncode: raise ValueError('slot status refused: '+err.decode(errors='replace'))
    states = {r['slot']:r for r in json.loads(out)['slots']}
    hashes = {}
    for slot in ['build','run']:
        token = leases[slot]
        if not re.fullmatch(r'[0-9a-f]{64}',token): raise ValueError('bad private lease')
        token_sha = hashlib.sha256(token.encode()).hexdigest(); state = states[slot]
        if state.get('state') != 'HELD' or state.get('holder') != policy['holder'] or state.get('token_sha256') != token_sha: raise ValueError('both exact caller slot leases required')
        hashes[slot] = {'generation':state['generation'],'token_sha256':token_sha}
    return hashes


class Memory(C.Structure):
    _fields_ = [('length',W.DWORD),('load',W.DWORD)] + [(n,C.c_uint64) for n in ['total_phys','available_phys','total_page','available_page','total_virtual','available_virtual','extended']]


class BasicLimits(C.Structure):
    _fields_ = [('process_time',C.c_int64),('job_time',C.c_int64),('flags',W.DWORD),('min_working_set',C.c_size_t),('max_working_set',C.c_size_t),('active_process_limit',W.DWORD),('affinity',C.c_size_t),('priority',W.DWORD),('scheduling',W.DWORD)]


class IOCounters(C.Structure):
    _fields_ = [(n,C.c_uint64) for n in ['read_ops','write_ops','other_ops','read_bytes','write_bytes','other_bytes']]


class ExtendedLimits(C.Structure):
    _fields_ = [('basic',BasicLimits),('io',IOCounters),('process_memory_limit',C.c_size_t),('job_memory_limit',C.c_size_t),('peak_process_memory',C.c_size_t),('peak_job_memory',C.c_size_t)]


class JobAccounting(C.Structure):
    _fields_ = [(n,C.c_int64) for n in ['user','kernel','period_user','period_kernel']] + [(n,W.DWORD) for n in ['faults','total','active','terminated']]


class ProcessMemory(C.Structure):
    _fields_ = [('cb',W.DWORD),('page_faults',W.DWORD)] + [(n,C.c_size_t) for n in ['peak_working_set','working_set','peak_paged_pool','paged_pool','peak_nonpaged_pool','nonpaged_pool','pagefile','peak_pagefile','private']]


def capture(pipe, path, cap, overflow, results, key):
    """Bound every log write; drain discarded bytes until owned Job is retired."""
    total = written = 0
    try:
        with Path(path).open('xb') as f:
            while True:
                chunk = pipe.read(65536)
                if not chunk: break
                total += len(chunk); take = min(len(chunk),cap-written)
                if take: f.write(chunk[:take]); written += take
                if take != len(chunk): overflow.set()
        results[key] = {'total_bytes':total,'written_bytes':written,'overflow':total > cap}
    except BaseException as exc:
        results[key] = {'failure':type(exc).__name__}; overflow.set()
    finally: pipe.close()


def run_job(argv, cwd, env, policy, out, stem):
    """One Windows Job, no native memory cap, zero-active before returning."""
    if os.name != 'nt': raise ValueError('Windows native runner required')
    kernel = C.WinDLL('kernel32',use_last_error=True); nt = C.WinDLL('ntdll')
    kernel.CreateJobObjectW.argtypes = [C.c_void_p,W.LPCWSTR]; kernel.CreateJobObjectW.restype = W.HANDLE
    kernel.SetInformationJobObject.argtypes = [W.HANDLE,C.c_int,C.c_void_p,W.DWORD]
    kernel.QueryInformationJobObject.argtypes = [W.HANDLE,C.c_int,C.c_void_p,W.DWORD,C.c_void_p]
    kernel.AssignProcessToJobObject.argtypes = [W.HANDLE,W.HANDLE]
    kernel.TerminateJobObject.argtypes = [W.HANDLE,W.UINT]; kernel.CloseHandle.argtypes = [W.HANDLE]
    nt.NtResumeProcess.argtypes = [W.HANDLE]; nt.NtResumeProcess.restype = C.c_long
    def sample():
        m = Memory(); m.length = C.sizeof(m)
        if not kernel.GlobalMemoryStatusEx(C.byref(m)): raise C.WinError(C.get_last_error())
        import shutil
        return {'physical_available':m.available_phys,'commit_headroom':m.available_page,'disk_free':shutil.disk_usage(out).free}
    def active():
        a = JobAccounting()
        if not kernel.QueryInformationJobObject(job,1,C.byref(a),C.sizeof(a),None): raise C.WinError(C.get_last_error())
        return a.active
    initial = sample()
    if initial['commit_headroom'] < policy['minimum_commit_headroom'] or initial['disk_free'] < policy['minimum_disk_free']: raise ValueError('resource preflight refused')
    job = kernel.CreateJobObjectW(None,None)
    if not job: raise C.WinError(C.get_last_error())
    limits = ExtendedLimits(); limits.basic.flags = 0x2000
    process = None; threads = []; reason = None; results = {}; samples = [initial]; began = time.monotonic(); overflow = threading.Event()
    try:
        if not kernel.SetInformationJobObject(job,9,C.byref(limits),C.sizeof(limits)): raise C.WinError(C.get_last_error())
        process = subprocess.Popen(argv,cwd=cwd,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE,creationflags=4)
        if not kernel.AssignProcessToJobObject(job,W.HANDLE(int(process._handle))): process.kill(); process.wait(); raise C.WinError(C.get_last_error())
        for key,pipe in [('stdout',process.stdout),('stderr',process.stderr)]:
            thread = threading.Thread(target=capture,args=(pipe,Path(out)/(stem+'.'+key),policy[key+'_bytes'],overflow,results,key),daemon=True)
            thread.start(); threads.append(thread)
        if nt.NtResumeProcess(W.HANDLE(int(process._handle))) != 0: raise ValueError('resume refused')
        while process.poll() is None:
            s = sample(); samples.append(s)
            if overflow.is_set(): reason = 'OUTPUT_OR_LOG_CAP'
            elif time.monotonic()-began >= policy['timeout_seconds']: reason = 'TIMEOUT'
            elif s['commit_headroom'] < policy['minimum_commit_headroom']: reason = 'LOW_COMMIT'
            elif s['disk_free'] < policy['minimum_disk_free']: reason = 'LOW_DISK'
            if reason: kernel.TerminateJobObject(job,124); break
            time.sleep(.05)
        process.wait()
        if active(): reason = reason or 'DESCENDANTS_AFTER_ROOT'; kernel.TerminateJobObject(job,125)
        while active(): time.sleep(.05)
        for thread in threads: thread.join()
        if overflow.is_set(): reason = reason or 'OUTPUT_OR_LOG_CAP'
        if not kernel.QueryInformationJobObject(job,9,C.byref(limits),C.sizeof(limits),None): raise C.WinError(C.get_last_error())
        cpu = JobAccounting()
        if not kernel.QueryInformationJobObject(job,1,C.byref(cpu),C.sizeof(cpu),None): raise C.WinError(C.get_last_error())
        memory = ProcessMemory(); memory.cb = C.sizeof(memory)
        kernel.K32GetProcessMemoryInfo.argtypes = [W.HANDLE,C.POINTER(ProcessMemory),W.DWORD]
        rss_available = kernel.K32GetProcessMemoryInfo(W.HANDLE(int(process._handle)),C.byref(memory),C.sizeof(memory))
        return {'claim':'SOURCE','argv':list(argv),'cwd':str(cwd),'exit':process.returncode,'wall_seconds':time.monotonic()-began,'guard_reason':reason,'success':process.returncode == 0 and reason is None,'streams':results,'active_job_processes_at_retirement':0,'native_memory_cap':None,'peak_process_commit':limits.peak_process_memory,'peak_job_commit':limits.peak_job_memory,'root_peak_working_set':memory.peak_working_set if rss_available else None,'root_working_set_measurement':'OS peak on owned root process; job aggregate RSS UNAVAILABLE','job_user_cpu_100ns':cpu.user,'job_kernel_cpu_100ns':cpu.kernel,'minimum_physical_available':min(s['physical_available'] for s in samples),'minimum_commit_headroom':min(s['commit_headroom'] for s in samples),'minimum_disk_free':min(s['disk_free'] for s in samples),'physical_pressure':'warning only'}
    finally:
        if process is not None:
            if process.poll() is None: kernel.TerminateJobObject(job,126); process.wait()
            while active(): kernel.TerminateJobObject(job,126); time.sleep(.05)
            for thread in threads: thread.join()
        kernel.CloseHandle(job)


def exact_listing(path, selector, expected):
    text = Path(path).read_text(encoding='utf-8')
    actual = [line[:-6] for line in text.splitlines() if line.endswith(': test')]
    if actual != ([selector] if expected else []): raise ValueError('zero/wrong/duplicate discovery')


SINGLETON_SUMMARY = re.compile(r'test result: ok\. 1 passed; 0 failed; 0 ignored; 0 measured; [0-9]+ filtered out; finished in [0-9]+\.[0-9]+s')


def singleton_pass(path,selector):
    """libtest --nocapture --test-threads=1 prints `test <selector> ... ` before the case runs, so the case's own output
    may continue that line. Accept only: the header, exactly one test start (ours), the case's result token `ok` just
    before the blank line that precedes the one exact summary, and nothing after it. The token is decided on its own line,
    the ignored form first: `ignored` or `ignored, <reason>` to the line's end refuses even when the reason ends in `ok`."""
    lines = Path(path).read_bytes().decode('utf-8').split('\n'); start = 'test '+selector+' ... '
    if lines[:2] != ['','running 1 test'] or len(lines) < 3 or not lines[2].startswith(start): raise ValueError('wrong/non-singleton outcome')
    if sum(line.startswith('test ') and ' ... ' in line for line in lines) != 1: raise ValueError('wrong/non-singleton outcome')
    if [i for i,line in enumerate(lines) if line.startswith('test result:')] != [len(lines)-3] or [lines[-4],lines[-2],lines[-1]] != ['','',''] or not SINGLETON_SUMMARY.fullmatch(lines[-3]): raise ValueError('missing singleton summary')
    tail = '\n'.join(lines[2:-4])[len(start):].rsplit('\n',1)[-1]
    token = 'ignored' if re.search(r'ignored(, .*)?\Z',tail) else 'FAILED' if tail.endswith('FAILED') else 'ok' if tail.endswith('ok') else 'missing token'
    if token != 'ok': raise ValueError('case result not ok: '+token)


def main():
    p = argparse.ArgumentParser();p.add_argument('--policy',required=True);p.add_argument('--policy-sha256',required=True);p.add_argument('--private-leases',required=True);p.add_argument('--output',required=True)
    a = p.parse_args(); policy_path = Path(a.policy)
    if sha(policy_path) != a.policy_sha256: raise ValueError('policy digest drift')
    policy = json.loads(policy_path.read_bytes()); root = validate(policy)
    out = Path(a.output).resolve()
    if out.exists() or out.is_relative_to(root) or Path(a.private_leases).resolve().is_relative_to(out): raise ValueError('fresh external output/private external leases required')
    lease_hashes = verify_leases(policy,a.private_leases); out.mkdir(parents=True)
    selector = policy['selector']; exe = str(Path(policy['executable']['path']).resolve())
    env = {k:v for k,v in os.environ.items() if not k.startswith('LOOM_PB9_')}
    if policy['population'] in ['S','D']: env['LOOM_PB9_'+policy['population']] = str(Path(policy['fixture']['path']).resolve())
    results = []; failure = None
    try:
        for stem,extra in [('list',[]),('ignored_list',['--ignored'])]:
            results.append(run_job([exe,'--list','--exact',selector,*extra],root,env,policy,out,stem))
            if not results[-1]['success']: raise ValueError('discovery process failed')
            exact_listing(out/(stem+'.stdout'),selector,stem == 'list' or policy['expected_ignored'])
        verify_leases(policy,a.private_leases); pinned(policy['fixture'])
        extra = ['--ignored'] if policy['expected_ignored'] else []
        results.append(run_job([exe,'--exact',selector,'--nocapture','--test-threads=1',*extra],root,env,policy,out,'case'))
        if not results[-1]['success']: raise ValueError('case process failed')
        singleton_pass(out/'case.stdout',selector)
    except BaseException as exc: failure = {'type':type(exc).__name__,'message':str(exc)}
    finally:
        try:
            source_bookend(policy); pinned(policy['fixture']); pinned(policy['executable']); verify_leases(policy,a.private_leases)
        except BaseException as exc: failure = failure or {'type':type(exc).__name__,'message':str(exc)}
        record = {'claim':'SOURCE execution only','status':'PASS_SINGLETON' if failure is None else 'FAIL_NO_PARTIAL_SUCCESS','policy_sha256':a.policy_sha256,'runner_sha256':sha(__file__),'selector':selector,'source_inventory_sha256':policy['source_inventory']['sha256'],'executable_sha256':policy['executable']['sha256'],'fixture':policy['fixture'],'lease_hashes':lease_hashes,'environment_sha256':hashlib.sha256(canonical(env)).hexdigest(),'runs':results,'failure':failure,'caller_obligation':'Release own run then build tokens only after this runner and all owned Jobs finish; program never releases caller slots','approval':'NONE','qualified_domains':[]}
        (out/'RUN_RESULT.json').write_text(json.dumps(record,indent=2)+'\n',encoding='utf-8',newline='\n')
    if failure: raise SystemExit(1)


if __name__ == '__main__': main()
