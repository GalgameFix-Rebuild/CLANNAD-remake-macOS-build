"""Publish completed image jobs before catalog/build, without racing generation."""
import json
import argparse
import hashlib
import shutil
from pathlib import Path
from catalog_chapter_art import main as catalog

BASE=Path(__file__).resolve().parents[1]

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--batch',default='april16-18')
    args=parser.parse_args()
    path=BASE/'assets/art/chapter-provenance.json'
    records=json.loads(path.read_text());index={r['resource']:i for i,r in enumerate(records)}
    batch=BASE/'artifacts'/args.batch
    snapshots=[json.loads(file.read_text()) for file in sorted((batch/'generated').glob('*.json'))]
    for row in snapshots:
        staged=batch/'staged'/f"{row['resource']}.png"
        output=BASE/row['output']
        if row['resource'] in index:
            current=records[index[row['resource']]]
            assert current['sha256']==row['sha256'],f"Stale publish cache for {row['resource']}; synchronize the current art first"
        if staged.is_file():
            assert hashlib.sha256(staged.read_bytes()).hexdigest()==row['sha256']
            output.parent.mkdir(parents=True,exist_ok=True)
            shutil.copyfile(staged,output)
        assert (BASE/row['output']).is_file()
        if row['resource'] in index:records[index[row['resource']]]=row
        else:index[row['resource']]=len(records);records.append(row)
    path.write_text(json.dumps(records,ensure_ascii=False,indent=2)+'\n')
    catalog()

if __name__=='__main__':main()
