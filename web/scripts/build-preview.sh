#!/usr/bin/env bash
# Builds a self-contained static preview (hash routing + a JSON snapshot of the API)
# into web/build-preview. Needs the server built: cargo build --release in server/.
set -euo pipefail
cd "$(dirname "$0")/.."
PREVIEW=1 npx vite build
# The hash-routed shell links its assets from the site root; make them relative so it works under any path.
sed -i 's#"/app/#"./app/#g; s#href="/favicon.svg"#href="./favicon.svg"#' build-preview/index.html
sed -i 's#<title>actiVIty</title>#<title>actiVIty preview</title>\n\t\t<meta name="claude:search" content="A preview of actiVIty, a tracker for community GTA VI PC port builds. Browse a ranked table of builds with published scores, open a build for its benchmark, score history and screenshots, compare two builds or estimate performance on your hardware. Dark and light Mesh design with a sidebar and command palette." />#' build-preview/index.html
db=$(mktemp -d)/preview.db
port=8090
DATABASE_URL="sqlite://$db" TRACKER=off BIND="127.0.0.1:$port" WEB_DIR=build ../server/target/release/activity-server >/dev/null 2>&1 &
pid=$!
trap 'kill $pid' EXIT
for _ in $(seq 50); do curl -sf "http://127.0.0.1:$port/api/health" >/dev/null && break; sleep 0.2; done
out=build-preview/data
mkdir -p "$out/builds"
get() { curl -sf "http://127.0.0.1:$port/api/$1" -o "$out/$2"; }
get overview overview.json
get "builds?removed=true" builds-all.json
get "activity?limit=200" activity.json
get method method.json
get estimator estimator.json
get news news.json
get discord discord.json
get review review.json
for id in $(python3 -c "import json,sys;print(' '.join(b['id'] for b in json.load(open('$out/builds-all.json'))['builds']))"); do
  get "builds/$id" "builds/$id.json"
done
# Bundle each build's icon so the preview doesn't depend on outside image hosts.
python3 - "$out" <<'PY'
import json, os, re, subprocess, sys, glob
out = sys.argv[1]; root = os.path.dirname(out); icons = os.path.join(root, "icons"); os.makedirs(icons, exist_ok=True)
builds = json.load(open(f"{out}/builds-all.json"))["builds"]
local = {}
for b in builds:
    cands = [b.get("avatarUrl")]
    m = re.match(r"https://github\.com/([^/]+)", b.get("repoUrl") or "")
    if m: cands.append(f"https://avatars.githubusercontent.com/{m.group(1)}?s=96")
    for u in filter(None, cands):
        dest = os.path.join(icons, b["id"])
        r = subprocess.run(["curl", "-sfL", "--max-time", "15", "-o", dest, "-w", "%{content_type}", u], capture_output=True, text=True)
        ct = r.stdout
        if r.returncode == 0 and ct.startswith("image/"):
            ext = {"image/png": "png", "image/jpeg": "jpg", "image/webp": "webp", "image/gif": "gif", "image/svg+xml": "svg"}.get(ct.split(";")[0], "png")
            os.rename(dest, f"{dest}.{ext}"); local[b["id"]] = f"./icons/{b['id']}.{ext}"; break
        if os.path.exists(dest): os.remove(dest)
def fix(o):
    if isinstance(o, dict):
        if o.get("id") in local and "avatarUrl" in o: o["avatarUrl"] = local[o["id"]]
        for v in o.values(): fix(v)
    elif isinstance(o, list):
        for v in o: fix(v)
for f in glob.glob(f"{out}/**/*.json", recursive=True):
    d = json.load(open(f)); fix(d); json.dump(d, open(f, "w"))
print(f"Bundled {len(local)}/{len(builds)} build icons")
PY
echo "Preview written to web/build-preview"
