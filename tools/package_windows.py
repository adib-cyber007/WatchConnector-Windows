"""Assemble an offline Windows bundle from a clean build. No user profile content."""
import argparse
from pathlib import Path
import hashlib
import json
import os
import re
import subprocess
import zipfile

ROOT = Path(__file__).resolve().parents[1]
RELEASE = ROOT/'apple-watch-companion/build/windows/x64/runner/Release'
DIST = ROOT/'build/dist'
PACKAGE = 'WatchConnector-Windows-v1.0.0-x64'
SCRIPTS = ['tools/'+s for s in ('start.ps1','run_windows_companion.ps1','windows_controller.ps1','windows_controller_driver.cs')]
DOCS = ['README.md','SETUP.md','BUILD.md','RECOVERY.md','NOTICE.md','LICENSE','apple-watch-bridge/NOTICE',
        '1 - Check PC.cmd','2 - Start Watch Connector.cmd']
TOP = ('apple_watch_companion.exe','watch_core_ffi.dll','watch-windows-hci.exe','flutter_windows.dll',
       'file_selector_windows_plugin.dll','dartjni.dll')
DATA = ('app.so','icudtl.dat','flutter_assets/AssetManifest.bin','flutter_assets/FontManifest.json',
        'flutter_assets/NativeAssetsManifest.json','flutter_assets/NOTICES.Z','flutter_assets/fonts/MaterialIcons-Regular.otf',
        'flutter_assets/packages/cupertino_icons/assets/CupertinoIcons.ttf','flutter_assets/shaders/ink_sparkle.frag',
        'flutter_assets/shaders/stretch_effect.frag')
def digest(data):
    return hashlib.sha256(data).hexdigest()

def add(files, name, data):
    if name in files or name.startswith('/') or '..' in name.split('/') or ':' in name:
        raise ValueError('Unsafe or repeated entry '+name)
    if re.search(r'(?i)\.(dpapi|key|pfx|pem|sealed|log|sqlite|pdb|db|jks|p12|awkb1|mobileprovision)$|pair-public|control-endpoint|controller-leases',name):
        raise ValueError('Private or debug file '+name)
    lowered = data.lower().replace(b'\x00',b'')
    home = str(Path.home()).lower().encode()
    for marker in (home,home.replace(b'\\',b'/'),home.replace(b'\\',b'\\\\'),b'-----begin private key-----',
                   b'-----begin rsa private key-----',b'github_pat_',b'awkb1:'):
        if marker in lowered:
            raise ValueError('Private data marker in '+name)
    files[name]=data

def notices(files, release):
    metadata = json.loads(subprocess.check_output(['cargo','metadata','--offline','--locked',
                          '--format-version=1','--filter-platform','x86_64-pc-windows-msvc'], cwd=ROOT))
    rows=[]
    for package in metadata['packages']:
        if not package.get('source'): continue
        label=package['name']+'-'+package['version']
        rows.append(label+' | '+str(package['license'])+' | https://crates.io/crates/'+package['name']+'/'+package['version'])
        for f in Path(package['manifest_path']).parent.iterdir():
            if f.is_file() and f.name.lower().startswith(('licen','notice','copying','copyright')):
                add(files,'licenses/rust/'+label+'/'+f.name,f.read_bytes())
    add(files,'licenses/Rust-dependencies.txt',('\n'.join(sorted(rows))+'\n').encode())
    for jar in (release/'protocol').glob('*.jar'):
        with zipfile.ZipFile(jar) as z:
            for n in z.namelist():
                if n.startswith('META-INF/') and n.split('/')[-1].upper().startswith(('LICENSE','NOTICE','COPYING')):
                    add(files,'licenses/java/'+jar.stem+'/'+n,z.read(n))

def assemble(release):
    files={}
    for name in DOCS+SCRIPTS:
        add(files,name,(ROOT/name).read_bytes())
    for name in list(TOP)+['data/'+s for s in DATA]+['firmware/rtl8852bu_fw.bin','firmware/LICENCE.rtlwifi_firmware.txt']:
        add(files,'app/'+name,(release/name).read_bytes())
    if digest(files['app/firmware/rtl8852bu_fw.bin'])!='cab2be475f16080a8ac79f054f39b4bac1f95495b04a60a65d2986b9708f50fd':
        raise ValueError('Realtek firmware mismatch')
    p=release/'protocol/protocol-manifest.json'
    m=json.loads(p.read_bytes())
    if 'watch-windows-protocol.jar' not in m['artifacts']:
        raise ValueError('No Windows worker')
    add(files,'app/protocol/protocol-manifest.json',p.read_bytes())
    for name,sha in m['artifacts'].items():
        if not re.fullmatch(r'[\w.+-]+\.jar',name): raise ValueError('Bad JAR path')
        data=(release/'protocol'/name).read_bytes()
        if digest(data)!=sha: raise ValueError(name+' checksum mismatch')
        add(files,'app/protocol/'+name,data)
    for p in (release/'jre').rglob('*'):
        if not p.is_file(): continue
        if not p.resolve().is_relative_to((release/'jre').resolve()): raise ValueError('External runtime link')
        add(files,'app/'+p.relative_to(release).as_posix(),p.read_bytes())
    for name in ('app/jre/bin/java.exe','app/jre/lib/modules','app/jre/legal/java.base/LICENSE'):
        if name not in files: raise ValueError('Missing '+name)
    notices(files,release)
    for p in (ROOT/'licenses').rglob('*'):
        if p.is_file(): add(files,p.relative_to(ROOT).as_posix(),p.read_bytes())
    add(files,'START HERE.txt',files['README.md'])
    add(files,'FILES.sha256',''.join(digest(d)+'  '+k+'\n' for k,d in sorted(files.items())).encode())
    DIST.mkdir(parents=True,exist_ok=True)
    out=DIST/(PACKAGE+'.zip')
    with zipfile.ZipFile(out,'w',zipfile.ZIP_DEFLATED,compresslevel=6) as z:
        for k,d in sorted(files.items()): z.writestr(PACKAGE+'/'+k,d)
    with zipfile.ZipFile(out) as z:
        if z.testzip() or len(z.namelist())!=len(files): raise ValueError('ZIP integrity failed')
    checksum=digest(out.read_bytes())+'  '+out.name+'\n'
    (DIST/'SHA256SUMS.txt').write_text(checksum,encoding='ascii')
    print(len(files),'files',out.stat().st_size,'bytes',checksum)

if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('--release',type=Path,default=RELEASE,help='Clean Windows Release directory')
    assemble(parser.parse_args().release.resolve())
