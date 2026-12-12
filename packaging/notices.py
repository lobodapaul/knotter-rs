"""Collect license texts for crates in the selected release builds."""
from pathlib import Path
import hashlib, subprocess, tomllib
root = Path(__file__).resolve().parents[1]
registry = next((Path.home()/'.cargo/registry/src').glob("index.crates.io-*"))
packages=set()
for target in ('x86_64-unknown-linux-gnu','x86_64-pc-windows-gnu'):
    deps = subprocess.check_output(['cargo','tree','--locked','--target',target,'--prefix','none','--edges','normal,build','--format','{p}'],cwd=root,text=True)
    for line in deps.splitlines():
        name,ver,*_=line.split()
        if name!='knotter-rs':
            packages.add((name,ver[1:]))
groups={}
index=[]
for name,ver in sorted(packages):
    path=registry/f'{name}-{ver}'
    meta=tomllib.loads((path/'Cargo.toml').read_text())['package']
    license_id=meta.get('license',meta.get('license-file','see crate source'))
    keys=[]
    candidates=[p for p in path.iterdir() if p.name.lower().startswith(('license','licence','copyright','copying','notice'))]
    if name=='epaint_default_fonts':
        candidates.extend((path/'fonts').glob('*.txt'))
    if 'Apache-2.0' in license_id and not candidates or name=='epaint_default_fonts':
        candidates.append(Path('/usr/share/common-licenses/Apache-2.0'))
    if license_id=='BSL-1.0':candidates.append(Path('/usr/share/common-licenses/BSL-1.0'))
    for p in sorted(set(candidates)):
        if not p.is_file() or p.suffix=='.html':continue
        text='\n'.join(line.rstrip() for line in p.read_text(encoding='utf-8',errors='replace').splitlines()).strip()
        if len(text)<20:continue
        key=hashlib.sha256(text.encode()).hexdigest()[:12]
        groups[key]=text;keys.append(key)
    authors=', '.join(meta.get('authors',[]))
    index.append(f"{name} {ver}   {license_id}   {' '.join(keys)}   {authors}".rstrip())
    if not keys:print('No packaged license text:',name,ver,license_id)
result='Knotter RS 0.2.0 by Paul Loboda\n\nIncludes code adapted from Knotter by Mattia Basaglia and the original Knotter letter designs. See COPYING and AUTHORS.\n\nRust dependency notices\n\nThe identifiers next to each dependency point to the texts below.\nPackage source archives are available at https://crates.io/crates/NAME/VERSION.\n\n'+'\n'.join(index)+'\n\n'
for key,text in groups.items():result+=f'\n[{key}]\n{text}\n'
(root/'THIRD-PARTY.txt').write_text(result)
