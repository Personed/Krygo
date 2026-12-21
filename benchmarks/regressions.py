"""Report material, repeated slowdowns. Never treat invalid samples as a pass."""
import argparse
import json
from pathlib import Path
from statistics import median


def compare(label, before, after):
    # The benchmark clocks return integer nanoseconds. Reject bool as well as
    # NaN/infinity, absent values and nonpositive times.
    if (not isinstance(before, list) or not isinstance(after, list) or
            len(before) != len(after) or not before or
            any(type(n) is not int or n <= 0 for series in (before, after) for n in series)):
        raise ValueError('Invalid samples for ' + label)
    delta = median(after) / median(before) - 1
    slower = sum(b > a for a, b in zip(before, after))
    if delta >= 0.10 and slower >= 0.75 * len(before):
        return f'{label} +{delta:.1%} ({slower}/{len(before)} slower)'
    return None


def http_pairs(rows, route, clients):
    # Runner order reverses between rounds. Join on round, never on row order.
    pairs = {'before': {}, 'after': {}}
    for row in rows:
        name = row['name']
        if name not in pairs or (row['route'], row['clients']) != (route, clients):
            continue
        index = row['round']
        if type(index) is not int or index < 0 or index in pairs[name]:
            raise ValueError(f'Invalid HTTP round for {name} {route} {clients}')
        pairs[name][index] = row
    rounds = range(len(pairs['before']))
    if not rounds or any(set(side) != set(rounds) for side in pairs.values()):
        raise ValueError(f'Unpaired HTTP rounds for {route} {clients}')
    return [[side[i] for i in rounds] for side in pairs.values()]


def analyze(root):
    found = False
    for file in sorted(root.rglob('*.json')):
        if file.name not in ('samples.json', 'edits.json', 'api.json'):
            continue
        data = json.loads(file.read_bytes())
        rows = data['rows']
        if not rows:
            raise ValueError(f'No samples in {file}')
        if file.name == 'api.json':
            # Check all Krygo loads, including bursts. Require both routes
            # and both versions even if only one side reported a new load.
            levels = {1, 8} | {r['clients'] for r in rows if r['name'] in ('before', 'after')}
            for route in ('/health', '/profile'):
                for clients in sorted(levels):
                    series = http_pairs(rows, route, clients)
                    for metric in ('wall_ns', 'p95_ns'):
                        yield compare(f'{route} {clients} clients {metric}',
                                      *[[r[metric] for r in side] for side in series])
            found = True
            continue
        # run.py's cross-language archive is descriptive, with no baseline.
        if 'versions' in data and 'baseline' not in data and all(
                'name' in r and 'before' not in r and 'after' not in r for r in rows):
            continue
        prefix = 'large module' if file.name == 'edits.json' else str(file.parent.relative_to(root))
        seen = set()
        for row in rows:
            key = prefix + ' ' + row['workload']
            if key in seen or 'before' not in row or 'after' not in row:
                raise ValueError('Invalid pair for ' + key)
            seen.add(key)
            a, b = row['before'], row['after']
            if isinstance(a, dict) and isinstance(b, dict):
                for metric in ('run_ns', 'build_ns'):
                    yield compare(key + ' ' + metric, a.get(metric), b.get(metric))
            else:
                yield compare(key, a, b)
            found = True
    if not found:
        raise ValueError(f'No paired benchmarks in {root}')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('root', type=Path)
    parser.add_argument('--strict', action='store_true')
    args = parser.parse_args()
    if not args.root.is_dir():
        raise SystemExit('Benchmark directory missing')
    alerts = list(filter(None, analyze(args.root)))
    for alert in alerts:
        print('::warning title=Krygo performance::' + alert)
    print(len(alerts), 'performance warnings')
    if args.strict and alerts:
        raise SystemExit(1)
