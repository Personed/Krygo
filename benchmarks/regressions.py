"""Report material, repeated slowdowns. Do not fail a release on noisy hosted timing."""
import argparse
import json
from pathlib import Path
from statistics import median


def compare(label, before, after):
    if len(before)!=len(after) or not before or min(before+after)<=0:
        raise ValueError('Invalid samples for '+label)
    delta=median(after)/median(before)-1
    slower=sum(b>a for a,b in zip(before,after))
    if delta>=0.10 and slower>=0.75*len(before):
        return f'{label} +{delta:.1%} ({slower}/{len(before)} slower)'
    return None


def analyze(root):
    for file in sorted(root.rglob('samples.json')):
        data=json.loads(file.read_bytes())
        for row in data['rows']:
            a,b=row['before'],row['after']
            key=str(file.parent.relative_to(root))+' '+row['workload']
            if isinstance(a,dict):
                for metric in ('run_ns','build_ns'):
                    yield compare(key+' '+metric,a[metric],b[metric])
            elif isinstance(a,list):
                yield compare(key,a,b)
    for file in root.rglob('edits.json'):
        for row in json.loads(file.read_bytes())['rows']:
            yield compare('large module '+row['workload'],row['before'],row['after'])
    for file in root.rglob('api.json'):
        rows=json.loads(file.read_bytes())['rows']
        for route in ['/health','/profile']:
            for clients in [1,8]:
                for metric in ['wall_ns','p95_ns']:
                    series=[[r[metric] for r in rows if (r['name'],r['route'],r['clients'])==(name,route,clients)]
                            for name in ['before','after']]
                    yield compare(f'{route} {clients} clients {metric}',*series)


if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('root',type=Path)
    parser.add_argument('--strict',action='store_true')
    args=parser.parse_args()
    alerts=list(filter(None,analyze(args.root)))
    if not args.root.is_dir():
        raise SystemExit('Benchmark directory missing')
    for alert in alerts:
        print('::warning title=Krygo performance::'+alert)
    print(len(alerts),'performance warnings')
    if args.strict and alerts:
        raise SystemExit(1)
