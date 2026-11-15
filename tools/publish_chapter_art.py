"""Publish completed image jobs before catalog/build, without racing generation."""
import json
import shutil
from pathlib import Path
from catalog_chapter_art import main as catalog

BASE=Path(__file__).resolve().parents[1]

def main():
    path=BASE/'assets/art/chapter-provenance.json'
    records=json.loads(path.read_text());index={r['resource']:i for i,r in enumerate(records)}
    snapshots=[json.loads(file.read_text()) for file in sorted((BASE/'artifacts/april16-18/generated').glob('*.json'))]
    for row in snapshots:
        staged=BASE/'artifacts/april16-18/staged'/f"{row['resource']}.png"
        if staged.is_file():shutil.copyfile(staged,BASE/row['output'])
        assert (BASE/row['output']).is_file()
        if row['resource'] in index:records[index[row['resource']]]=row
        else:index[row['resource']]=len(records);records.append(row)
    path.write_text(json.dumps(records,ensure_ascii=False,indent=2)+'\n')
    catalog()

if __name__=='__main__':main()
