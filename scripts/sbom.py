"""Deterministic SPDX 2.3 inventory of the locked compiler dependency graph."""
from datetime import datetime, timezone
import json
import re
from pathlib import Path
import subprocess
import tomllib

ROOT = Path(__file__).resolve().parents[1]


def generate(commit):
    lock = tomllib.loads((ROOT / 'Cargo.lock').read_text(encoding='utf-8'))['package']
    timestamp = int(subprocess.check_output(['git', 'show', '-s', '--format=%ct', commit], cwd=ROOT))
    created = datetime.fromtimestamp(timestamp, timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ')
    base = 'https://github.com/Personed/Krygo'
    packages, links = [], []
    # SPDX 2.3 section 7.2 limits identifiers to letters, digits, dots and
    # hyphens. Keep Cargo names and package URLs unchanged.
    ids = {(p['name'], p['version']): re.sub(r'[^A-Za-z0-9.-]', '-', f"SPDXRef-{p['name']}-{p['version']}")
           for p in lock}
    if len(set(ids.values())) != len(lock):
        raise ValueError('Ambiguous SPDX identifiers in compiler inventory')
    for p in lock:
        name, version = p['name'], p['version']
        ref = ids[name,version]
        package = dict(SPDXID=ref, name=name, versionInfo=version, filesAnalyzed=False,
                       copyrightText='NOASSERTION',licenseDeclared='NOASSERTION',licenseConcluded='NOASSERTION')
        if name=='krygo':
            package['downloadLocation'] = f'git+{base}.git@{commit}'
            links.append(dict(spdxElementId='SPDXRef-DOCUMENT',relationshipType='DESCRIBES',relatedSpdxElement=ref))
        else:
            if p['source'] != 'registry+https://github.com/rust-lang/crates.io-index':
                raise ValueError('Unrecognized dependency source')
            package.update(downloadLocation=f'https://crates.io/api/v1/crates/{name}/{version}/download',
                           checksums=[dict(algorithm='SHA256',checksumValue=p['checksum'])],
                           externalRefs=[dict(referenceCategory='PACKAGE-MANAGER',referenceType='purl',
                                              referenceLocator=f'pkg:cargo/{name}@{version}')])
        packages.append(package)
        for dep in p.get('dependencies', []):
            parts=dep.split()
            target, = [key for (n,v),key in ids.items() if n==parts[0] and (len(parts)==1 or v==parts[1])]
            links.append(dict(spdxElementId=ref,relationshipType='DEPENDS_ON',relatedSpdxElement=target))
    data = dict(spdxVersion='SPDX-2.3', dataLicense='CC0-1.0', SPDXID='SPDXRef-DOCUMENT',
                documentNamespace=f'{base}/sbom/{commit}', name='Krygo compiler '+commit,
                creationInfo=dict(created=created,creators=['Tool: krygo-sbom-1.3.0']),
                packages=packages,relationships=links)
    return json.dumps(data,sort_keys=True,indent=2)+'\n'


if __name__=='__main__':
    revision = subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip()
    out = ROOT/'target'/'compiler.spdx.json'
    out.parent.mkdir(parents=True,exist_ok=True)
    out.write_bytes(generate(revision).encode())
