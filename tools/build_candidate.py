#!/usr/bin/env python3
"""Build and verify against the prepared NCLR engine and its shipped WASM std."""
import argparse
import hashlib
import pathlib
import re
import shutil
import subprocess
import tempfile
import tomllib
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
STD_HASHES = {
    'horizon-wasm-std-1.99.1.wasm': 'c1d04e08fb402134fb849ae6cb5d5af518c1e5612d715a75b3757c2a5bd3ec5f',
    'horizon-wasm-std-1.99.1_legacy-darwin.wasm': '3e961c6b0eaac00c85b7c8d203b41165b6f6337cbf6592bbd5e0410d875ee1c1',
    'horizon-wasm-std-69ab572-legacy.wasm': '123d39c44516ea2fed47f9a8099b5a96e35a675cf802a7e9aa4d149cb781296b',
}
p = argparse.ArgumentParser()
p.add_argument('--version', default=tomllib.loads((ROOT/'Cargo.toml').read_text())['package']['version'])
p.add_argument('--output', type=pathlib.Path, default=ROOT/'dist')
p.add_argument('--engine', type=pathlib.Path, default=ROOT/'.horizon/sdk/api')
p.add_argument('--std-dir', required=True, type=pathlib.Path)
p.add_argument('--prepare-only', action='store_true')
args = p.parse_args()
if not re.fullmatch(r'[0-9]+\.[0-9]+\.[0-9]+(?:-[A-Za-z0-9.]+)?', args.version):
    raise SystemExit('Invalid version')
engine = args.engine.resolve()
for filename, digest in STD_HASHES.items():
    path = args.std_dir/filename
    if not path.is_file() or hashlib.sha256(path.read_bytes()).hexdigest() != digest:
        raise SystemExit(f'Wrong or missing NCLR V2.2.1 standard library: {path}')
if not (engine/'crates/horizon-mod-wasm/src/bin/nclr-wasm-verify.rs').exists():
    raise SystemExit('Prepare the NCLR engine (not the upstream Horizon SDK).')
# NCLR cargo-horizon-mod recognizes an engine checkout only when the project
# and its API dependency are both inside the checkout. Follow its smoke fixture.
(engine/'target').mkdir(exist_ok=True)
work = pathlib.Path(tempfile.mkdtemp(prefix='av-nclr-candidate-', dir=engine/'target'))
for d in ('src', 'assets', 'data', 'tools'):
    shutil.copytree(ROOT/d, work/d)
for n in ('Cargo.toml','Cargo.lock','horizon-mod.toml','README.md','LICENSE','LICENSE.template','DEVELOPMENT.md','REFERENCE_COVERAGE.md','TEST_PLAN_NEXT.md','FINAL_COVERAGE.md','QUICK_TEST_ZH.md','ANIMATION_CAST_ZH.md','MUSTARD_SQUAD_ZH.md','COMBAT_GUARD_LOOT_ZH.md','NCLR_COMPATIBILITY.md'):
    if (ROOT/n).is_file():
        shutil.copy2(ROOT/n, work/n)
cargo = work/'Cargo.toml'
v = cargo.read_text().replace('.horizon/sdk/api/crates/horizon-mod-api', '../../crates/horizon-mod-api')
cargo.write_text(re.sub(r'(?m)^version = "[^"]+"', f'version = "{args.version}"', v, count=1) + '\n[workspace]\n')
lock = work/'Cargo.lock'
v = lock.read_text()
lock.write_text(re.sub(r'(name = "mod-annoying-villagers-nclr"\nversion = ")[^"]+"', r'\g<1>'+args.version+'"', v, count=1))
manifest = work/'horizon-mod.toml'
v = manifest.read_text().split('[wasm]')[0].rstrip()+'\n'
manifest.write_text(re.sub(r'(?m)^version = "[^"]+"', f'version = "{args.version}"', v, count=1))
m = tomllib.loads(manifest.read_text())
assert m['id'] == 'annoying_villagers_nclr' and m['version'] == args.version and 'wasm' not in m
print('Prepared:', work, flush=True)
if args.prepare_only:
    raise SystemExit(0)
tool = engine/'target/fast/cargo-horizon-mod'
verifier = engine/'target/fast/nclr-wasm-verify'
subprocess.run([str(tool), 'horizon-mod', 'build', '--wasm'], cwd=work, check=True)
hmod = work/'target/horizon-mod/annoying_villagers_nclr.hmod'
subprocess.run([str(tool), 'horizon-mod', 'check', str(hmod)], cwd=work, check=True)
subprocess.run([str(verifier), str(args.std_dir.resolve()), str(hmod)], cwd=work, check=True)
with zipfile.ZipFile(hmod) as packed:
    if packed.testzip() is not None:
        raise SystemExit('Bad HMOD ZIP CRC')
    manifest = tomllib.loads(packed.read('horizon-mod.toml').decode())
    if (manifest['id'], manifest['name'], manifest['version']) != ('annoying_villagers_nclr', '烦人的村民', args.version):
        raise SystemExit('HMOD identity changed; refusing to deliver')
    if manifest['wasm']['sha512'] != hashlib.sha512(packed.read('mod.wasm')).hexdigest():
        raise SystemExit('WASM manifest checksum mismatch')
args.output.mkdir(parents=True, exist_ok=True)
out = args.output/'烦人的村民.hmod'
if out.exists():
    raise SystemExit(f'Output exists; verified package remains at {hmod}')
shutil.copy2(hmod, out)
print('Verified NCLR package:', out)
