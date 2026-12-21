"""Loopback Vértice API. Identical client, fresh connections, no timed compilation."""
import argparse
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
import hashlib
import http.client
import json
import math
import os
from pathlib import Path
import platform
import shutil
from statistics import median
import subprocess
import sys
import threading
from tempfile import TemporaryDirectory
from time import perf_counter_ns


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
EXT = '.exe' if os.name == 'nt' else ''
HEALTH = b'{"service":"vertice","ok":true}'
GRANTS = ['--allow-listen', '127.0.0.1:0', '--allow-read', 'data', '--allow-write', 'data']


def build(work, compilers, languages):
    def compile(*command, env=None):
        subprocess.run(command, check=True, env=env, timeout=240, stdout=subprocess.DEVNULL)
    servers = {}
    shutil.copytree(ROOT / 'examples/vertice', work / 'game')
    game = work / 'game/api.kg'
    source = game.read_text(encoding='utf-8')
    assert source.count('127.0.0.1:8080') == 1
    game.write_bytes(source.replace('127.0.0.1:8080', '127.0.0.1:0').encode())
    wrapper, lib = work / ('instrument'+EXT), work / 'libmeter.rlib'
    compile('rustc', '--edition=2021', HERE / 'instrument.rs', '-o', wrapper)
    compile('rustc', '--edition=2021', '--crate-type=rlib', '-O', HERE / 'meter.rs', '-o', lib)
    for label, cli in compilers.items():
        for counted in [False, True]:
            key = label + ('-meter' if counted else '')
            out = work / (key + EXT)
            env = dict(os.environ, RUSTC=str(wrapper), KRYGO_METER=str(lib)) if counted else None
            compile(cli, 'build', game, '-o', out, env=env)
            servers[key] = [out, *GRANTS]
    if 'go' in languages:
        out = work / ('health-go'+EXT)
        compile('go', 'build', '-o', out, HERE / 'health.go')
        servers['go'] = [out]
    out = work / ('health-rust'+EXT)
    compile('rustc', '--edition=2021', '-O', HERE / 'health.rs', '-o', out)
    servers.update(rust=[out], python=[sys.executable, HERE / 'health.py'], node=['node', HERE / 'health.js'])
    return servers, hashlib.sha256(game.read_bytes()).hexdigest()


@contextmanager
def start(command, work):
    with TemporaryDirectory(dir=work) as folder:
        (Path(folder) / 'data').mkdir()
        print("Starting", *command, flush=True)
        t = perf_counter_ns()
        proc = subprocess.Popen(command, cwd=folder, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        try:
            with ThreadPoolExecutor(1) as pool:
                line = pool.submit(proc.stderr.readline)
                try:
                    message = line.result(timeout=60)
                except TimeoutError:
                    proc.kill()
                    raise
            assert b'127.0.0.1:' in message, message
            port = int(message.rsplit(b':', 1)[1])
            assert send(port, '/health')[1] == HEALTH
            startup = perf_counter_ns()-t
            yield proc, port, startup
        finally:
            if proc.poll() is None:
                proc.kill()
            proc.wait(timeout=10)
            proc.stderr.close()


def send(port, route, command=None):
    t = perf_counter_ns()
    client = http.client.HTTPConnection('127.0.0.1', port, timeout=10)
    try:
        client.request('POST' if command else 'GET', route,
                       json.dumps({'command': command}) if command else None,
                       {'Connection': 'close', 'Content-Type': 'application/json'})
        res = client.getresponse()
        data = res.read()
        assert res.status == 200, (route, res.status, data)
        return perf_counter_ns()-t, data
    finally:
        client.close()


def season(port, work):
    commands = (work / 'game/season.txt').read_text(encoding='utf-8').splitlines()[:4]
    for command in commands:
        send(port, '/commands', command)
    data = send(port, '/profile')[1]
    profile = json.loads(data)
    assert profile['credits'] == 13350 and len(profile['journal']) == 4
    return data


def request_batch(request, concurrency, count, snapshot):
    """Use the same warm-up, start gate and clock boundaries in both HTTP probes."""
    if count < concurrency:
        raise ValueError("The first wave needs one request per client")
    with ThreadPoolExecutor(concurrency) as pool:
        if concurrency > 8:
            # Force creation of the full worker pool before timing. Use
            # a common starting gate on the first measured wave.
            gate = threading.Barrier(concurrency, timeout=30)
            list(pool.map(lambda _: gate.wait(), range(concurrency)))
        def timed(i):
            if concurrency > 8 and i < concurrency:
                gate.wait()
            return request(i)
        list(pool.map(request, range(16)))
        before = snapshot()
        t = perf_counter_ns()
        times = list(pool.map(timed, range(count)))
        wall = perf_counter_ns()-t
        after = snapshot()
    return times, wall, before, after


def measure(proc, port, route, expected, concurrency, count):
    import psutil
    memory = psutil.Process(proc.pid)

    def request(_):
        ns, payload = send(port, route)
        if payload != expected:
            raise ValueError('Incorrect HTTP response')
        return ns

    times, wall, before, after = request_batch(request, concurrency, count, lambda: memory.memory_info().rss)
    row = dict(route=route, clients=concurrency, samples_ns=times, wall_ns=wall,
               payload_bytes=len(expected), payload_sha256=hashlib.sha256(expected).hexdigest(),
               rss_before=before, rss_after=after, requests_per_second=count*1e9/wall)
    for pct in [50, 95, 99]:
        row[f'p{pct}_ns'] = sorted(times)[math.ceil(count*pct/100)-1]
    return row


def allocations(command, work):
    # No meter instructions or stderr writes in the timings above.
    with start(command, work) as (proc, port, _):
        def sample():
            kind, value = proc.stderr.readline().split()
            assert kind == b'ALLOC'
            return int(value)
        sample()
        season(port, work)
        for _ in range(5):
            sample()
        rows = {}
        for route in ['/health', '/profile']:
            rows[route] = []
            for _ in range(16):
                send(port, route)
                rows[route].append(sample())
        return rows


def balanced_order(servers, index):
    """Even-sized Williams design. Balance position and immediate predecessor."""
    n = len(servers)
    if not n or n % 2:
        raise ValueError("Balanced order needs an even number of servers")
    offsets = [0]
    for step in range(1, n // 2):
        offsets.extend((step, -step))
    offsets.append(n // 2)
    return [servers[(index + offset) % n] for offset in offsets]


def main(args):
    compilers = {'before': args.baseline.resolve(), 'after': args.candidate.resolve()}
    versions = {k: subprocess.check_output([cli, '--version'], text=True).strip() for k,cli in compilers.items()}
    languages = ['rust', 'node', 'python']
    if not args.skip_go:
        languages.append('go')
    for name in languages:
        cmd = {'go':['go','version'], 'rust':['rustc','-V'], 'node':['node','-v'], 'python':[sys.executable,'-V']}[name]
        versions[name] = subprocess.check_output(cmd, text=True).strip()
    data = dict(system=platform.system(), machine=platform.machine(), versions=versions,
                startups_ns={}, allocations={}, rows=[])
    with TemporaryDirectory() as tmp:
        work=Path(tmp)
        servers, data['source_sha256']=build(work,compilers,languages)
        reference = None
        names = [*compilers, *languages]
        if args.balanced and (len(names) % 2 or args.rounds % len(names)):
            raise ValueError("Use complete balanced cycles with an even number of servers")
        for round_number in range(args.rounds):
            order = names if round_number % 2 == 0 else names[::-1]
            if args.balanced:
                order = balanced_order(names, round_number)
            for name in order:
                with start(servers[name], work) as (proc, port, startup):
                    data['startups_ns'].setdefault(name, []).append(startup)
                    cases = {'/health': HEALTH}
                    if name in compilers:
                        profile = season(port,work)
                        if reference is None:
                            reference = profile
                        assert profile == reference
                        cases['/profile'] = profile
                    for route, expected in cases.items():
                        # Repeat both gated bursts in the longer confirmation.
                        # Keep language and balanced-order controls at 1 and 8.
                        levels = [1, 8]
                        if name in compilers and not args.balanced:
                            levels.extend([32, 128])
                        for clients in levels:
                            row = measure(proc, port, route, expected, clients, max(args.samples, clients))
                            data['rows'].append(dict(name=name, round=round_number, **row))
        for name in compilers:
            data['allocations'][name] = allocations(servers[name+'-meter'],work)
    for name, values in data['startups_ns'].items():
        print(name, 'startup through first response (ms)', round(median(values)/1e6, 3),flush=True)
    args.out.parent.mkdir(exist_ok=True,parents=True)
    args.out.write_text(json.dumps(data,separators=(',',':'))+'\n',encoding='utf-8')


if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('baseline',type=Path)
    parser.add_argument('candidate',type=Path)
    parser.add_argument('out',type=Path)
    parser.add_argument('--skip-go',action='store_true', help='local smoke tests only')
    parser.add_argument('--balanced', action='store_true', help='balance all positions in a separate confirmation')
    parser.add_argument('--rounds',type=int,default=4)
    parser.add_argument('--samples',type=int,default=200)
    main(parser.parse_args())
