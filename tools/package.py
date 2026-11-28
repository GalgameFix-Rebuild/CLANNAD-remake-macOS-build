"""Bundle a native binary and its notices on the platform that built it."""
from pathlib import Path
import argparse,os,platform,shutil,subprocess,plistlib,tarfile,zipfile

base=Path(__file__).resolve().parents[1]
FONT_NOTICES = [
    ('assets/fonts/OFL.txt', 'licenses/FONT-LICENSE.txt'),
    ('assets/branding/staff/OFL-Allura.txt', 'licenses/ALLURA-LICENSE.txt'),
    ('packaging/licenses/Noto-CJK-NOTICE.txt', 'licenses/NOTO-CJK-NOTICE.txt'),
]
parser=argparse.ArgumentParser()
parser.add_argument('--profile',choices=['release','debug'],default='release')
args=parser.parse_args()
system=platform.system().lower()
arch=platform.machine().lower()
name=f'clannad-remake-{system}-{arch}'
output=base/'dist'/name
output.mkdir(parents=True,exist_ok=True)
package_files=[]
source=base/'target'/args.profile/('clannad-remake.exe' if system=='windows' else 'clannad-remake')
if not source.exists():raise SystemExit(f'Build the executable first: {source}')
if system=='darwin':
    app=output/'CLANNAD.app/Contents'
    (app/'MacOS').mkdir(parents=True,exist_ok=True)
    binary=app/'MacOS/clannad-remake'
    with (app/'Info.plist').open('wb') as f:
        plistlib.dump(dict(CFBundleName='CLANNAD',CFBundleDisplayName='CLANNAD 春日坂道',CFBundleExecutable='clannad-remake',CFBundleIdentifier='org.springhill.clannad-remake',CFBundlePackageType='APPL',CFBundleShortVersionString='0.2.0',NSHighResolutionCapable=True),f)
    package_files.append(app/'Info.plist')
else:binary=output/source.name
shutil.copy2(source,binary)
package_files.append(binary)
if system!='windows':binary.chmod(0o755)
if system=='linux':
    for relative in ['tools/install_linux_desktop.py',
                     'packaging/linux/org.springhill.clannad-remake.desktop.in',
                     'assets/branding/app-icon.png']:
        destination=output/relative
        destination.parent.mkdir(parents=True,exist_ok=True)
        shutil.copy2(base/relative,destination)
        package_files.append(destination)
    shutil.copy2(base/'packaging/linux/README.txt',output/'README-Linux.txt')
    package_files.append(output/'README-Linux.txt')
if args.profile=='debug' and system=='linux' and shutil.which('strip'):
    subprocess.run(['strip',str(binary)],check=True)
# Ship player-facing runtime files and notices; development records stay in Git.
for relative, name_ in FONT_NOTICES:
    destination=output/name_
    destination.parent.mkdir(parents=True,exist_ok=True)
    shutil.copy2(base/relative,destination)
    package_files.append(destination)
if system=='linux':
    archive=output.with_suffix('.tar.gz')
    # Most of the embedded PNG/OGG data is already compressed.
    with tarfile.open(archive,'w:gz',compresslevel=1) as f:
        for p in package_files:
            f.add(p,arcname=p.relative_to(output.parent),recursive=False)
else:
    archive=output.with_suffix('.zip')
    with zipfile.ZipFile(archive,'w',zipfile.ZIP_DEFLATED) as f:
        for p in package_files:
            f.write(p,p.relative_to(output.parent))
print('Native package:',output)
print('Archive:',archive)
