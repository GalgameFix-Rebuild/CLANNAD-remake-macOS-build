"""Package the dependency-free page; all runtime assets stay inside dist/."""
from pathlib import Path
import shutil

HERE = Path(__file__).resolve().parent


def main():
    output = HERE / 'dist'
    output.mkdir(exist_ok=True)
    for name in ('index.html', 'styles.css', 'app.js', 'data.js'):
        shutil.copyfile(HERE / name, output / name)
    if (output / 'images').exists():
        shutil.rmtree(output / 'images')
    shutil.copytree(HERE / 'images', output / 'images')
    print('Built self-contained static page:', output)


if __name__ == '__main__':
    main()
