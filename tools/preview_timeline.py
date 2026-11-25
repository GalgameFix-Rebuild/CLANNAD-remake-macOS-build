"""Serve the editable timeline and read the remake's compiled script and artwork."""
import argparse
import io
import json
import os
import re
import struct
from collections import defaultdict
from functools import lru_cache
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlsplit

from PIL import Image

GAME = Path(__file__).resolve().parents[1]
HERE = GAME / "assets/ui/timeline"
ASSETS = GAME / "assets"
ART = ASSETS / "art"
EDITABLE = ("index.html", "timeline.css", "timeline.js", "graph.js", "route-layout.js", "branches.js", "viewport.js", "minimap.js")
OPENING = dict(snow="snow", road="road", gate="gate", sky="sky", hill="road", uphill="uphill",
               **{f"nagisa_{c}": f"nagisa-{c}" for c in "abcde"})
SPECIAL = dict(BG300="snow", BG031="road", BG033="gate", BG080="sky", BG011="uphill",
               **{f"FGNG01{c.upper()}": f"nagisa_{c}" for c in "abcde"})

def read(path):
    return json.loads(path.read_bytes())

def encode(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode()

class Library:
    def __init__(self):
        story = read(ASSETS / "story/opening.json")
        self.story_id = story["id"]
        self.lines = {n["id"]: n for n in story["nodes"]}
        self.graph = read(ASSETS / "story/timeline.json")
        self.nodes = {n["id"]: n for n in self.graph["nodes"]}
        self.scenes = {}
        self.menus = defaultdict(list)
        for n in self.nodes.values():
            if n.get("options"):
                for m in {n["entry_message"], *n.get("entry_messages", [])}:
                    self.menus[m].append(n)
            else:
                self.scenes[n["entry_message"]] = n["id"]
        # An ending has no target in the navigation graph. Some scenes have
        # both a normal successor and a path that ends before reaching it.
        endings = set(read(ASSETS / "direction/opening.json")["terminal_messages"])
        for message, scene in self.scenes.items():
            pending, visited = [message], {message}
            while pending:
                line = pending.pop()
                if line in endings:
                    self.nodes[scene]["can_end"] = True
                    break
                for target in self.lines[line]["alternatives"]:
                    if target not in self.scenes and target not in visited:
                        visited.add(target)
                        pending.append(target)
        self.graph_payload = encode(self.graph)
        self.assets = {}
        layouts = {v[0]: list(map(float, v[1:])) for v in
                   (line.split("\t") for line in (ART / "chapter-layout.tsv").read_text().splitlines())}
        folders = re.findall(r'"(assets/(?:art|cinematics)/[^"]+)"', (GAME / "build.rs").read_text())
        for folder in sorted(set(folders)):
            for path in sorted((GAME / folder).glob("*.png")):
                key = path.stem
                rect = None
                if key in layouts:
                    x0, y0, x1, y1, top, *bottom = layouts[key]
                    with path.open("rb") as f:
                        width, height = struct.unpack(">II", f.read(24)[16:24])
                    scale = ((bottom or [720])[0] - top) / (y1 - y0)
                    rect = (640-(x0+x1)*scale/2, top-y0*scale, width*scale, height*scale)
                self.assets[key] = (path, rect)
        for scene, name in OPENING.items():
            folder = "opening-v4" if name in ("uphill", "nagisa-e") else "opening-v3"
            self.assets["scene:"+scene] = (ART / folder / (name+".png"), None)
        self.save_dir = Path(os.getenv("XDG_DATA_HOME", Path.home()/".local/share")) / "clannad-remake/saves" / self.story_id
        self.visited_stills = {}

    def progress(self):
        found, photos, visits = {}, {}, {}
        for file in (self.save_dir/"timeline").glob("*.json"):
            try:
                visit = read(file)
                message = visit["message"]
                options = visit.get("options", [])
                node = next((n["id"] for n in self.menus[message] if [o["text"] for o in n["options"]] == options), None) if options else self.scenes.get(message)
                visits[visit["id"]] = (node, visit.get("parent"), visit.get("option"), options)
                if node:
                    stage = visit["stage"]
                    if stage["now_ms"] >= found.get(node, -1):
                        found[node] = stage["now_ms"]
                        state = stage["state"]
                        art = visit.get("preview_art") or (state.get("resource"), state.get("portraits", []))
                        photos[node] = (art[0], tuple(art[1]), message)
            except (OSError, ValueError, KeyError):
                continue
        try:
            slot = read(self.save_dir/"slot-0.json")
            cursor = None if slot.get("review") else (slot.get("timeline_visit") or [None])[0]
            saved = None if slot.get("review") else self.scenes.get(slot["node_id"])
        except (OSError, ValueError, KeyError):
            cursor = saved = None
        path, seen, answer = [], set(), ""
        while cursor in visits and cursor not in seen:
            seen.add(cursor)
            node, parent, option, _ = visits[cursor]
            if node and (not path or path[-1] != node):
                path.append(node)
            if not answer and parent in visits and isinstance(option,int) and option < len(visits[parent][3]):
                answer = visits[parent][3][option]
            cursor = parent
        self.visited_stills = photos
        return dict(current=next(iter(path), saved or self.graph["entry_node"]), visited=list(found), path=path[::-1], answer=answer)

    def picture(self, key, width):
        n = self.nodes.get(key)
        msg = n["entry_message"] if n else key
        line = self.lines[msg]
        bg, portraits, _ = self.visited_stills.get(key, (line.get("background"), tuple(line.get("portraits", [])), msg))
        scene = line.get("scene")
        if msg == "hill.00020": bg = "scene:road"
        elif bg in (None, "", "CURRENT", "SIRO", "KURO") and scene in OPENING: bg = "scene:"+scene
        elif bg not in self.assets and bg in SPECIAL: bg = "scene:"+SPECIAL[bg]
        return self.compose(bg, portraits, width)

    @lru_cache(maxsize=640)
    def compose(self, bg, portraits, width):
        height = round(width*9/16)
        stage = Image.new("RGBA", (width,height), {"SIRO":"white","AKA":"red"}.get(bg,"black"))
        for key in (bg, *portraits):
            lit = key+"_WINDOW_RIGHT" if key and bg=="BG018" else ""
            info = self.assets.get(lit) or self.assets.get(key)
            if not info:
                if key in ("KURO","SIRO","AKA"): stage.paste({"KURO":"black","SIRO":"white","AKA":"red"}[key],(0,0,width,height))
                continue
            path, rect = info
            x,y,w,h = rect if rect and key != bg else (0,0,1280,720)
            scale = width/1280
            with Image.open(path) as src:
                rendered = src.convert("RGBA").resize((max(1,round(w*scale)),max(1,round(h*scale))), Image.Resampling.BILINEAR)
                stage.alpha_composite(rendered,(round(x*scale),round(y*scale)))
        out = io.BytesIO()
        stage.convert("RGB").save(out, "WEBP", quality=82, method=2)
        return out.getvalue()

class Handler(SimpleHTTPRequestHandler):
    def __init__(self,*args,**kwargs):
        super().__init__(*args,directory=str(HERE),**kwargs)

    def send_head(self):
        path = urlsplit(self.path).path
        self.editable = path.lstrip("/") in EDITABLE
        if self.editable:
            # The HTTP date has second precision; two quick edits can have the same date.
            del self.headers["If-Modified-Since"]
        return super().send_head()

    def end_headers(self):
        if getattr(self, "editable", False):
            self.send_header("Cache-Control", "no-store")
        super().end_headers()

    def do_GET(self):
        path = urlsplit(self.path)
        if not path.path.startswith("/timeline/api/"):
            if path.path in {"/assets/art/opening-v4/uphill.png", "/assets/branding/clannad-wordmark.png"}:
                data = (GAME / path.path.lstrip("/")).read_bytes()
                self.send_response(200)
                self.send_header("Content-Type", "image/png")
                self.send_header("Content-Length", str(len(data)))
                self.end_headers()
                self.wfile.write(data)
                return
            name = path.path.removeprefix("/timeline/") or "index.html"
            if not path.path.startswith("/timeline/") or name not in EDITABLE:
                return self.send_error(404)
            self.path = "/" + name
            return super().do_GET()
        method = path.path.rsplit("/",1)[-1]
        key = parse_qs(path.query).get("id", [""])[0]
        mime = "application/json; charset=utf-8"
        cache = "no-store"
        try:
            if method == "progress": payload = encode(library.progress())
            elif method == "graph": payload = library.graph_payload
            elif method == "version": payload = encode([int((HERE/f).stat().st_mtime_ns//1000000) for f in EDITABLE])
            elif method == "image":
                width = 960 if parse_qs(path.query).get("large") == ["1"] else 320
                payload = library.picture(key,width)
                mime = "image/webp"
                cache = "private, max-age=60"
            else: return self.send_error(404)
        except KeyError: return self.send_error(404)
        self.send_response(200)
        self.send_header("Content-Type",mime)
        self.send_header("Content-Length",str(len(payload)))
        self.send_header("Cache-Control",cache)
        self.end_headers()
        try: self.wfile.write(payload)
        except (BrokenPipeError, ConnectionResetError): pass

if __name__ == "__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--port",type=int,default=4180)
    args=parser.parse_args()
    library=Library()
    print(f"http://127.0.0.1:{args.port}/timeline/",flush=True)
    ThreadingHTTPServer(("127.0.0.1",args.port),Handler).serve_forever()
