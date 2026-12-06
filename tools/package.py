"""Bundle a native binary and its notices on the platform that built it."""
from pathlib import Path
import argparse,os,platform,shutil,subprocess,tarfile,zipfile
from release_metadata import metadata, signing_identity, sign_archive
from verify_audio_policy import check_binary, check_package
from macos_bundle import inspect_macho, native_macos_arch, package_macos

base=Path(__file__).resolve().parents[1]
FONT_NOTICES = [
    ('assets/fonts/OFL.txt', 'licenses/FONT-LICENSE.txt'),
    ('assets/branding/staff/OFL-Allura.txt', 'licenses/ALLURA-LICENSE.txt'),
    ('packaging/licenses/Noto-CJK-NOTICE.txt', 'licenses/NOTO-CJK-NOTICE.txt'),
]
parser=argparse.ArgumentParser()
parser.add_argument('--profile',choices=['release','debug'],default='release')
parser.add_argument('--signing-config', type=Path, help='local publisher signing.json (never packaged)')
parser.add_argument('--bundle-resource-root', type=Path,
                    help='macOS only: explicitly authorized local resources, for personal testing (no publisher signing)')
parser.add_argument('--bundle-audio-helper', type=Path,
                    help='macOS arm64 only: prebuilt helper output from packaging/macos/build-audio-helper.sh (local testing)')
args=parser.parse_args()
system=platform.system().lower()
local_bundle = args.bundle_resource_root is not None or args.bundle_audio_helper is not None
if local_bundle:
    if system != 'darwin':
        parser.error('optional resource/helper bundles are supported on native macOS only')
    if args.signing_config is not None:
        parser.error('local resource/helper bundles cannot use publisher signing')

release=metadata()
identity=signing_identity(args.signing_config) if args.profile=='release' and not local_bundle else None
arch=native_macos_arch() if system=='darwin' else platform.machine().lower()
name=f'clannad-remake-v{release.version}-{system}-{arch}'
if local_bundle:
    name += '-local'
    if args.bundle_resource_root is not None:
        name += '-resources'
    if args.bundle_audio_helper is not None:
        name += '-helper'
output=base/'dist'/name
if system!='darwin':output.mkdir(parents=True,exist_ok=True)
package_files=[]
source=base/'target'/args.profile/('clannad-remake.exe' if system=='windows' else 'clannad-remake')
if not source.exists():raise SystemExit(f'Build the executable first: {source}')
if system=='darwin':
    system_version=platform.mac_ver()[0]
    expected=inspect_macho(source, arch, system_version)
    check_binary(source)
    archive=package_macos(output, source, 'CLANNAD.app',
        dict(CFBundleName='CLANNAD',CFBundleDisplayName='CLANNAD 春日坂道',CFBundleExecutable='clannad-remake',CFBundleIdentifier='org.springhill.clannad-remake',CFBundlePackageType='APPL',CFBundleShortVersionString=release.version,CFBundleVersion=str(release.build),NSHumanReadableCopyright=release.publisher,NSHighResolutionCapable=True),
        [(base/relative, name_) for relative, name_ in FONT_NOTICES],
        expected, system_version, check_package,
        (lambda archive: sign_archive(archive, identity)) if identity is not None else None,
        resource_root=args.bundle_resource_root,
        helper_output=args.bundle_audio_helper,
        helper_recipe=(base/'packaging/macos/build-audio-helper.sh')
                      if args.bundle_audio_helper is not None else None)
    if args.bundle_audio_helper is not None:
        print('Local-only audio helper: nested ad-hoc signature and matching source/license/recipe; no publisher signature')
    if args.bundle_resource_root is not None:
        print('Local-only resource bundle: exact external descriptors; no publisher signature')
    print('Verified Mach-O:',expected.arch,'minimum macOS',expected.minimum)
    print('Linked system dependencies:',', '.join(expected.dependencies))
    print('Native package:',output)
    print('Archive:',archive)
    raise SystemExit(0)
check_binary(source)
binary=output/source.name
shutil.copy2(source,binary)
package_files.append(binary)
if system!='windows':binary.chmod(0o755)
if system=='linux':
    recipe = base / 'packaging/linux/build-audio-helper.sh'
    helper = base / 'target/linux-audio-helper'
    subprocess.run(['bash', str(recipe), str(helper)], check=True)
    archive_name = (helper / 'source.name').read_text().strip()
    linux_files = [
        (helper / 'ffmpeg', 'tools/ffmpeg'),
        (helper / 'COPYING.LGPLv2.1', 'licenses/ffmpeg/COPYING.LGPLv2.1'),
        (helper / archive_name, 'licenses/ffmpeg/' + archive_name),
        (recipe, 'licenses/ffmpeg/build-audio-helper.sh'),
        (base / 'packaging/linux/README.txt', 'README-Linux.txt'),
    ]
    for relative in ('tools/install_linux_desktop.py',
                     'packaging/linux/org.springhill.clannad-remake.desktop.in',
                     'assets/branding/app-icon.png'):
        linux_files.append((base / relative, relative))
    for origin, relative in linux_files:
        destination = output / relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(origin, destination)
        package_files.append(destination)
if args.profile=='debug' and system=='linux' and shutil.which('strip'):
    subprocess.run(['strip',str(binary)],check=True)
# Ship player-facing runtime files and notices; development records stay in Git.
for relative, name_ in FONT_NOTICES:
    destination=output/name_
    destination.parent.mkdir(parents=True,exist_ok=True)
    shutil.copy2(base/relative,destination)
    package_files.append(destination)
if system=='linux':
    check_package(output)
    archive=output.with_name(output.name+'.tar.gz')
    # Most of the embedded PNG/OGG data is already compressed.
    with tarfile.open(archive,'w:gz',compresslevel=1) as f:
        for p in package_files:
            f.add(p,arcname=p.relative_to(output.parent),recursive=False)
else:
    check_package(output)
    archive=output.with_name(output.name+'.zip')
    with zipfile.ZipFile(archive,'w',zipfile.ZIP_DEFLATED) as f:
        for p in package_files:
            f.write(p,p.relative_to(output.parent))
print('Native package:',output)
print('Archive:',archive)
if identity is not None:
    sign_archive(archive, identity)
