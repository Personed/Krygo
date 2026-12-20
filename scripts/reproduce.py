"""Bind compiler bytes to the source and rustc used on each runner."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess


def record(dest):
    binary=Path('target/release')/('krygo.exe' if os.name=='nt' else 'krygo')
    row = dict(sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),
               commit=os.environ['GITHUB_SHA'], platform=os.environ['RUNNER_OS']+'-'+os.environ['RUNNER_ARCH'],
               rustc=subprocess.check_output(['rustc','-vV'],text=True).strip(),
               version=subprocess.check_output([binary,'--version'],text=True).strip())
    dest.write_text(json.dumps(row,indent=2)+'\n', encoding='utf-8')


def verify(root):
    for host in ['Linux-X64','Windows-X64','macOS-ARM64']:
        original=root/('krygo-'+host)
        first=json.loads((original/'build.json').read_bytes())
        second=json.loads((root/('replica-'+host)/'build.json').read_bytes())
        binary=original/('krygo.exe' if host=='Windows-X64' else 'krygo')
        sha=hashlib.sha256(binary.read_bytes()).hexdigest()
        if first != second or first['sha256']!=sha or first['platform']!=host or first['commit']!=os.environ['GITHUB_SHA']:
            raise ValueError(f'{host} build mismatch {first} {second} {sha}')
        print(host,sha,first['version'])


if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('path',type=Path)
    parser.add_argument('--verify',action='store_true')
    args=parser.parse_args()
    (verify if args.verify else record)(args.path)
