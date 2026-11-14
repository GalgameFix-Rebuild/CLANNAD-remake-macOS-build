"""Compare native manual/quick load banks across an actual engine restart."""
import argparse
import fcntl
from pathlib import Path
import shutil
import subprocess

from probe_original import ROOT, BASE, prepare, run_probe


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('name', help='Unique evidence fixture name.')
    parser.add_argument('--quick', action='store_true')
    args = parser.parse_args()
    ROOT.mkdir(parents=True, exist_ok=True)
    with (ROOT/'probe.lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        source = BASE/'tools/probes'/('quick-banks.ss' if args.quick else 'save-banks.ss')
        run = prepare(args.name, source.read_text(), {'#SYSTEM.EXTRA_INT_VALUE.000': '0'})
        run_probe(run, 35, phase='phase1')
        config = run/'source/Gameexe.ini'
        old = config.read_text()
        assert '#SYSTEM.EXTRA_INT_VALUE.000 = 0' in old
        config.write_text(old.replace('#SYSTEM.EXTRA_INT_VALUE.000 = 0', '#SYSTEM.EXTRA_INT_VALUE.000 = 1'))
        with (run/'phase2-compile.log').open('w') as out:
            subprocess.run([str(BASE/'.build-deps/media-venv/bin/siglus-ssu'), '-c', '--gei',
                            str(run/'source'), str(run/'game')], stdout=out, stderr=subprocess.STDOUT,
                           check=True, timeout=60)
        shutil.copy2(run/'game/Gameexe.dat', run/'game/GameexeZH.dat')
        run_probe(run, 35, label=1, marker=734922, phase='phase2')


if __name__ == '__main__':
    main()
