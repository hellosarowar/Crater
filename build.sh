#!/usr/bin/env bash
# Build Crater, bundle the Sculta MCP server, and pack the Windows installers
# (Crater-Setup-<ver>.exe and Crater-<ver>.msi).
set -euo pipefail
cd "$(dirname "$0")"
TC="+stable-x86_64-pc-windows-gnu" # this machine has no MSVC linker
MCP="upstream/sculta/target/release/sculta-mcp.exe"
VER="0.1.2"

if [ ! -f "$MCP" ]; then
  echo "== building sculta-mcp (first run only) =="
  ( cd upstream/sculta && cargo $TC build --release -p sculta-mcp )
fi

echo "== building crater =="
cargo $TC build --release

mkdir -p dist installer/payload
cp -f target/release/crater.exe dist/crater.exe
cp -f "$MCP" dist/sculta-mcp.exe
cp -f README.txt dist/README.txt
cp -f assets/icon.ico dist/icon.ico
cp -f dist/crater.exe installer/payload/crater.exe
cp -f dist/sculta-mcp.exe installer/payload/sculta-mcp.exe
cp -f README.txt installer/payload/README.txt

echo "== building setup exe =="
( cd installer && cargo $TC build --release )
cp -f installer/target/release/Crater-Setup.exe "dist/Crater-Setup-$VER.exe"

echo "== building msi =="
WIX="${WIX:-$HOME/.dotnet/tools/wix}"
if [ -x "$WIX" ] || command -v wix >/dev/null 2>&1; then
  WIX_BIN=$(command -v wix || echo "$WIX")
  ( cd installer/wix && "$WIX_BIN" build -arch x64 -o "../../dist/Crater-$VER.msi" crater.wxs )
else
  echo "SKIP msi: WiX not found (dotnet tool install --global wix --version 5.0.2)"
fi

echo "== done =="
ls -la dist
