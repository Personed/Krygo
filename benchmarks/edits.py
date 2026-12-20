"""A fixed total of 2,304 scoring functions with 1,936 in the edited file."""
import argparse
import hashlib
import json
from pathlib import Path
import platform
from statistics import median
from tempfile import TemporaryDirectory

from compare_tools import fixture, measure


def benchmark(work, compilers, samples):
    root = work / 'league'
    fixture(root)
    for i in range(24):
        count = 1936 if not i else 16
        (root / f'team{i}/rules.kg').write_bytes(''.join(
            f"pub fn score{j}(n: Int) -> Int {{ return n * {j+1} + {i} }}\n"
            for j in range(count)).encode())
    leaf = root / 'team0/rules.kg'
    original = leaf.read_bytes()
    edited = original.replace(b'n * 1 +', b'n * 2 +', 1)
    data = {'system': platform.system(), 'machine': platform.machine(), 'samples': samples,
            'teams': 24, 'functions': 2304, 'edited_module': 1936,
            'module_sha256': hashlib.sha256(original).hexdigest(), 'rows': []}
    caches = {name: work / name for name in compilers}
    order = list(compilers)
    for name, cli in compilers.items():
        measure(cli, root, caches[name], 'cold')
    for case in ['check', 'unchanged', 'edited']:
        row = {'workload': case, 'before': [], 'after': []}
        for i in range(samples + 2):
            if case == 'edited':
                leaf.write_bytes(original if i % 2 else edited)
            for name in order:
                cache = None if case == 'check' else caches[name]
                ns = measure(compilers[name], root, cache, case, partial=True)
                if i >= 2:
                    row[name].append(ns)
            order.reverse()
        row['delta_pct'] = (median(row['after']) / median(row['before']) - 1) * 100
        print(case, *(round(median(row[k])/1e6, 3) for k in compilers), 'ms', round(row['delta_pct'], 2), '%')
        data['rows'].append(row)
    data['cache_bytes'] = {k: sum(p.stat().st_size for p in v.rglob('*.kgc')) for k, v in caches.items()}
    return data


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('baseline', type=Path)
    parser.add_argument('candidate', type=Path)
    parser.add_argument('out', type=Path)
    parser.add_argument('--samples', type=int, default=60)
    args = parser.parse_args()
    if args.samples < 2 or args.samples % 2:
        parser.error('use an even number of pairs')
    with TemporaryDirectory() as directory:
        result = benchmark(Path(directory), dict(before=args.baseline.resolve(), after=args.candidate.resolve()), args.samples)
    args.out.parent.mkdir(exist_ok=True, parents=True)
    args.out.write_text(json.dumps(result, indent=2)+'\n', encoding='utf-8')
