"""Read immutable chapter exports without copying their large JSON files."""
import json
import re
import subprocess
from functools import lru_cache
from pathlib import Path

BASE = Path(__file__).resolve().parents[1]
REVISIONS = json.loads((BASE / 'tools/chapter-test-revisions.json').read_text())


@lru_cache(maxsize=12)
def historical(epoch, path):
    """Metadata belongs to the chapter's commit, not today's mutable export."""
    return json.loads(subprocess.check_output(
        ['git', 'show', f'{REVISIONS[epoch]}:{path}'], cwd=BASE))


def previous_art(scope):
    commit=scope.get('previous_art_manifest_revision',scope.get('previous_git_commit'))
    if commit is None:
        date=scope['previous_date']
        epoch=('april' if date[:2]=='04' else 'may')+date[2:]
        commit=REVISIONS[epoch]
    return json.loads(subprocess.check_output(
        ['git', 'show', f"{commit}:assets/art/chapter-provenance.json"], cwd=BASE))[:scope['previous_art_count']]


def fixture_reader(epoch):
    def read(path):
        path = str(path)
        match = re.fullmatch(r'(assets/(?:direction|story)/(?:opening|timeline))-(april\d+|may\d+)-complete-v5.json', path)
        if match:
            if (BASE / path).is_file():
                return json.loads((BASE / path).read_text())
            return historical(match[2], match[1] + '.json')
        if path in ['assets/direction/opening.json', 'assets/story/opening.json',
                    'assets/story/timeline.json', 'assets/story/timeline-scenes.json',
                    'assets/story/checkpoints.json', 'assets/story/art-review-checkpoints.json']:
            return historical(epoch, path)
        return json.loads((BASE / path).read_text())
    return read
