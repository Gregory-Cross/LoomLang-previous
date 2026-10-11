"""Writer-only mechanical binding, after the reviewed native build/probe.

Never runs an executable. Exact input observations are supplied separately.
No overwrite, path normalization, profile tuning, execution or authority mint.
"""
from pathlib import Path
import argparse
import hashlib

CAP = 65_536
ARTIFACT_CAP = 268_435_456
POST = ('frozen_driver_path','frozen_driver_sha256','kernel_layout','reference_layout','pilot_invocation_argv')

def sha(b):
    return hashlib.sha256(b).hexdigest()

def bounded(p, cap):
    size = p.stat().st_size
    if size > cap: raise ValueError('input cap')
    with p.open('rb') as f:
        b = f.read(size)
        if len(b) != size or f.read(1): raise ValueError('input changed extent')
    return b

def rows(b):
    if len(b) > CAP: raise ValueError('input cap')
    out = {}
    for line in b.decode('utf-8').splitlines():
        if not line or line.startswith('#'): continue
        k,v = line.split('=',1)
        if not v or k in out: raise ValueError('duplicate/empty')
        out[k] = v
    return out

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--template', required=True)
    ap.add_argument('--observations', required=True)
    ap.add_argument('--profile', required=True)
    a = ap.parse_args()
    template = bounded(Path(a.template), CAP)
    selected = rows(template)
    if len(selected) != 80: raise ValueError('80-key template required')
    observed = rows(bounded(Path(a.observations), CAP))
    if set(observed) != set(POST)-{'pilot_invocation_argv'}: raise ValueError('four exact probe observations required')
    exe = observed['frozen_driver_path']
    if not Path(exe).is_absolute(): raise ValueError('absolute observed executable required')
    size = Path(exe).stat().st_size
    if not 0 < size <= ARTIFACT_CAP: raise ValueError('artifact cap')
    artifact = bounded(Path(exe), ARTIFACT_CAP)
    if len(artifact) != size or sha(artifact) != observed['frozen_driver_sha256']: raise ValueError('artifact drift')
    path = Path(a.profile)
    if not path.is_absolute() or path.exists(): raise ValueError('fresh absolute output required')
    custody_path = Path(a.profile+'.custody')
    if custody_path.exists(): raise ValueError('custody output already exists')
    # Use the supplied string spelling. resolve(), case folding and normalized
    # separators would alter the post-build authority.
    argv = [exe,'--profile',a.profile,'--profile-cap-bytes','65536','--artifact-cap-bytes','268435456']
    observed['pilot_invocation_argv'] = '\x1f'.join(argv)
    text = template.decode('utf-8')
    for key in POST:
        marker = '{{POST_BUILD:'+key+'}}'
        if text.count(marker) != 1: raise ValueError('exact placeholder cardinality')
        value = observed[key]
        if any(c in value for c in '\r\n') or '{{POST_BUILD:' in value: raise ValueError('unsafe binding spelling')
        text = text.replace(marker,value)
    result = text.encode('utf-8')
    if len(result) > CAP: raise ValueError('materialized profile cap')
    receipt = {
        'schema':'cw5-post-build-custody-v1','purpose':'PD-5-static-qualification-only',
        'profile_template_sha256':sha(template),'profile_sha256':sha(result),
        'owner_record_sha256':'8e19cbaaede1ffbee31827431d4188bf58b4c7bb83d7319b70ad65500bde1713',
        'morning_record_sha256':'06fc329ac1ba869958ce3f6be38fd0685db9f682a07e5190fc095d8cd1c0330e',
        'c_review_output_sha256':'d5589a6f1a4a54321a58db665112cdf8610497839083c21f653c2de6feca4ce4',
        'b_review_output_sha256':'0d4ad791969b5aba10af1d31d312c6837507166eee2402e94e935265a9a95b83',
        **observed,
    }
    receipt_bytes = ''.join(k+'='+receipt[k]+'\n' for k in sorted(receipt)).encode('utf-8')
    if len(receipt_bytes) > CAP: raise ValueError('custody cap')
    path.parent.mkdir(parents=True,exist_ok=True)
    with path.open('xb') as f: f.write(result)
    with custody_path.open('xb') as f: f.write(receipt_bytes)
    print('PROFILE_SHA256='+sha(result))
    print('CUSTODY_SHA256='+sha(receipt_bytes))
    print('STATIC_ONLY; no executable was run by this binder')

if __name__ == '__main__': main()
