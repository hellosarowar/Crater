#!/usr/bin/env bash
# Create a GitHub release for Crater and upload the packaged binaries.
set -euo pipefail
cd "$(dirname "$0")/.."

export TOKEN=$(node -e "const fs=require('fs');const u=new URL(fs.readFileSync(process.env.HOME+'/.git-credentials','utf8').trim());process.stdout.write(u.password);")
OWNER="hellosarowar"
REPO="Crater"
TAG="v0.1.1"
NAME="Crater 0.1.1"
export REL="$PWD/.release.json"
export OUT="$PWD/.release.out"
export UPL="$PWD/.upload.out"

node -e "
const fs=require('fs');
const body={
  tag_name:'$TAG',
  target_commitish:'main',
  name:'$NAME',
  body:'Crater is a Windows desktop viewport for the Sculta 3D modeling engine.\\n\\nInstallers:\\n- Crater-Setup-0.1.1.exe (self-extracting, --silent supported)\\n- Crater-0.1.1.msi (WiX, x64, per-user)\\n\\nPortable: crater.exe + sculta-mcp.exe in one folder.\\n\\nSee README.md and docs/ for usage and build instructions.',
  draft:false,
  prerelease:false
};
fs.writeFileSync(process.env.REL,JSON.stringify(body));
"

curl -sS -X POST "https://api.github.com/repos/$OWNER/$REPO/releases" \
  -H "Authorization: Bearer $TOKEN" \
  -H "Accept: application/vnd.github+json" \
  -H "X-GitHub-Api-Version: 2022-11-28" \
  -d "@$REL" -o "$OUT"
node -e "const fs=require('fs');const r=JSON.parse(fs.readFileSync(process.env.OUT,'utf8')); console.log('id='+r.id+' html='+r.html_url); if(r.message) console.log('MSG='+r.message);"

UPLOAD_URL=$(node -e "const fs=require('fs');const r=JSON.parse(fs.readFileSync(process.env.OUT,'utf8')); process.stdout.write((r.upload_url||'').replace(/\{\?name,label\}/,''))")
if [ -z "$UPLOAD_URL" ]; then echo "no upload url"; cat "$OUT"; exit 1; fi

for f in dist/crater.exe dist/sculta-mcp.exe dist/Crater-Setup-0.1.1.exe dist/Crater-0.1.1.msi dist/README.txt dist/icon.ico; do
  base=$(basename "$f")
  echo "uploading $base ($(stat -c%s "$f") bytes)"
  curl -sS -X POST "$UPLOAD_URL?name=$base" \
    -H "Authorization: Bearer $TOKEN" \
    -H "Content-Type: application/octet-stream" \
    --data-binary "@$f" -o "$UPL"
  node -e "const fs=require('fs');const r=JSON.parse(fs.readFileSync(process.env.UPL,'utf8')); console.log('  -> '+(r.browser_download_url||r.message||'done'))"
done

rm -f "$REL" "$OUT" "$UPL"
echo "done"
