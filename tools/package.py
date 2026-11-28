"""Bundle a native binary and its notices on the platform that built it."""
from pathlib import Path
import argparse,os,platform,shutil,subprocess,plistlib,tarfile,zipfile

base=Path(__file__).resolve().parents[1]
parser=argparse.ArgumentParser()
parser.add_argument('--profile',choices=['release','debug'],default='release')
args=parser.parse_args()
system=platform.system().lower()
arch=platform.machine().lower()
name=f'clannad-remake-{system}-{arch}'
output=base/'dist'/name
output.mkdir(parents=True,exist_ok=True)
source=base/'target'/args.profile/('clannad-remake.exe' if system=='windows' else 'clannad-remake')
if not source.exists():raise SystemExit(f'Build the executable first: {source}')
if system=='darwin':
    app=output/'CLANNAD.app/Contents'
    (app/'MacOS').mkdir(parents=True,exist_ok=True)
    binary=app/'MacOS/clannad-remake'
    with (app/'Info.plist').open('wb') as f:
        plistlib.dump(dict(CFBundleName='CLANNAD',CFBundleDisplayName='CLANNAD 春日坂道',CFBundleExecutable='clannad-remake',CFBundleIdentifier='org.springhill.clannad-remake',CFBundlePackageType='APPL',CFBundleShortVersionString='0.2.0',NSHighResolutionCapable=True),f)
else:binary=output/source.name
shutil.copy2(source,binary)
if system!='windows':binary.chmod(0o755)
if system=='linux':
    for relative in ['tools/install_linux_desktop.py',
                     'packaging/linux/org.springhill.clannad-remake.desktop.in',
                     'assets/branding/app-icon.png']:
        destination=output/relative
        destination.parent.mkdir(parents=True,exist_ok=True)
        shutil.copy2(base/relative,destination)
    shutil.copy2(base/'packaging/linux/README.txt',output/'README-Linux.txt')
if args.profile=='debug' and system=='linux' and shutil.which('strip'):
    subprocess.run(['strip',str(binary)],check=True)
for file,name_ in [(base/'README.md','README.md'),(base/'assets/fonts/OFL.txt','FONT-LICENSE.txt'),(base/'assets/audio/provenance.json','AUDIO-PROVENANCE.json'),(base/'assets/branding/provenance.json','BRAND-PROVENANCE.json'),(base/'assets/art/title-v1/provenance.json','TITLE-ART-PROVENANCE.json')]:
    if file.exists():shutil.copy2(file,output/name_)
chapter_art=base/'assets/art/chapter-provenance.json'
sans_provenance=base/'assets/fonts/sans-provenance.json'
if sans_provenance.exists():shutil.copy2(sans_provenance,output/'FONT-SANS-PROVENANCE.json')
font_provenance=base/'assets/fonts/semibold-provenance.json'
if font_provenance.exists():shutil.copy2(font_provenance,output/'FONT-SEMIBOLD-PROVENANCE.json')
if chapter_art.exists():shutil.copy2(chapter_art,output/'CHAPTER-ART-PROVENANCE.json')
chapter_verification=base/'assets/art/april22-verification.json'
if chapter_verification.exists():shutil.copy2(chapter_verification,output/'APRIL22-VERIFICATION.json')
new_verification=base/'assets/art/april23-25-verification.json'
if new_verification.exists():shutil.copy2(new_verification,output/'APRIL23-25-VERIFICATION.json')
misae_verification=base/'assets/art/misae-april22-25-verification.json'
if misae_verification.exists():shutil.copy2(misae_verification,output/'MISAE-APRIL22-25-VERIFICATION.json')
april26_verification=base/'assets/art/april26-verification.json'
if april26_verification.exists():shutil.copy2(april26_verification,output/'APRIL26-VERIFICATION.json')
lighting_art=base/'assets/art/scene-lighting/provenance.json'
if lighting_art.exists():shutil.copy2(lighting_art,output/'SCENE-LIGHTING-PROVENANCE.json')
calendar_art=base/'assets/art/calendar-v1/provenance.json'
if calendar_art.exists():shutil.copy2(calendar_art,output/'CALENDAR-ART-PROVENANCE.json')
music_loops=base/'assets/audio/music-loops.json'
if music_loops.exists():shutil.copy2(music_loops,output/'MUSIC-LOOPS.json')
legacy_guide=output/'docs/fuko-sprite-guide.md'
if legacy_guide.exists():legacy_guide.unlink()
(output/'ART-PROVENANCE.json').unlink(missing_ok=True)
for name_ in ['settings.md','original-reference.md','opening-eight-scenes.md','title-screen.md','chapters-v5.md','date-calendar.md',
              'music-playback.md','timeline.md','chapter-one-audit.md','chapter-one-observations.md','character-sprite-guide.md']:
    guide=base/'docs'/name_
    if guide.exists():
        (output/'docs').mkdir(exist_ok=True)
        shutil.copy2(guide,output/'docs'/name_)
if system=='linux':
    archive=output.with_suffix('.tar.gz')
    # Most of the embedded PNG/OGG data is already compressed.
    with tarfile.open(archive,'w:gz',compresslevel=1) as f:f.add(output,arcname=output.name)
else:
    archive=output.with_suffix('.zip')
    with zipfile.ZipFile(archive,'w',zipfile.ZIP_DEFLATED) as f:
        for p in output.rglob('*'):
            if p.is_file():f.write(p,p.relative_to(output.parent))
print('Native package:',output)
print('Archive:',archive)
