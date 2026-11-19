"""Refresh the local review index; artwork stays at its existing project paths."""
from prepare import main as prepare


def main():
    prepare()
    print('Open art-review/index.html locally; no copied image bundle is created.')


if __name__ == '__main__':
    main()
