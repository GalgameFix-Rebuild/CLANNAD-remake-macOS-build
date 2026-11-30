"""Classify the tested PR merge and check changed Markdown without fetching game assets."""
import os
import posixpath
import subprocess
import sys
from html.parser import HTMLParser
from urllib.parse import unquote, urlsplit


def git(*args):
    return subprocess.check_output(["git", *args])


def names(*args):
    return [os.fsdecode(name) for name in git(*args).split(b"\0") if name]


def changed_paths():
    # pull_request checkout is a merge commit. Count both sides of a rename.
    return names("diff", "--no-renames", "--name-only", "-z", "HEAD^1", "HEAD")


def is_doc(path):
    return path.lower().endswith(".md")


def write_scope(paths):
    # A removed or renamed file can break a link in an untouched document.
    check_docs = any(map(is_doc, paths)) or bool(git(
        "diff", "--no-renames", "--diff-filter=D", "--name-only", "-z", "HEAD^1", "HEAD"
    ))
    with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
        print(f"docs={str(check_docs).lower()}", file=output)
        print(f"code={str(any(not is_doc(path) for path in paths)).lower()}", file=output)
        print("base=" + git("rev-parse", "HEAD^1").decode().strip(), file=output)


class Links(HTMLParser):
    def __init__(self):
        super().__init__()
        self.targets = set()

    def handle_starttag(self, tag, attrs):
        attr = {"a": "href", "img": "src"}.get(tag)
        if attr:
            value = dict(attrs).get(attr)
            if value:
                self.targets.add(value)


def local_targets(document, source, parser):
    links = Links()
    links.feed(parser.render(source))
    links.close()
    targets = set()
    for href in links.targets:
        url = urlsplit(href)
        if url.scheme or url.netloc or not url.path:
            continue
        path = unquote(url.path)
        path = path.lstrip("/") if path.startswith("/") else posixpath.join(posixpath.dirname(document), path)
        targets.add(posixpath.normpath(path))
    return targets


def check_docs(paths):
    from markdown_it import MarkdownIt

    parser = MarkdownIt("commonmark", {"html": True}).enable("table")
    tracked = set(names("ls-tree", "-r", "-t", "--name-only", "-z", "HEAD")) | {"."}
    previous = set(names("ls-tree", "-r", "-t", "--name-only", "-z", "HEAD^1")) | {"."}
    removed = previous - tracked
    changed = set(paths)
    errors = []
    # Keep Markdown's two-space hard line breaks; check conflict markers and blank EOF lines.
    subprocess.run(["git", "-c", "core.whitespace=-blank-at-eol", "diff", "--check",
                    "HEAD^1", "HEAD", "--", ":(icase)*.md"], check=True)
    for path in names("ls-files", "-z", "--", ":(icase)*.md"):
        if path not in changed and not removed:
            continue
        source = git("show", f"HEAD:{path}").decode()
        targets = local_targets(path, source, parser)
        unresolved = targets - tracked if path in changed else targets & removed
        if unresolved and path in previous and path in changed:
            old = git("show", f"HEAD^1:{path}").decode()
            # Local production notes already contain links outside the distributed source tree.
            unresolved -= local_targets(path, old, parser) - previous
        errors.extend(f"{path}: missing link target {target}" for target in sorted(unresolved))
    if errors:
        raise SystemExit("\n".join(errors))


if __name__ == "__main__":
    paths = changed_paths()
    if sys.argv[1:] == ["scope"]:
        write_scope(paths)
    elif sys.argv[1:] == ["docs"]:
        check_docs(paths)
    else:
        raise SystemExit("Usage: pr_checks.py scope|docs")
