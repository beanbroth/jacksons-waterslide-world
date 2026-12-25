#!/usr/bin/env bash
# bash tools/pack.sh <set> packs art/models/<set>/recipe.json into web/models/<set>.bin and shots/<set>.png
set -euo pipefail
cd "$(dirname "$0")/.."
blender=${BLENDER:-"/c/Program Files/Blender Foundation/Blender 5.1/blender.exe"}
mkdir -p shots web/models
"$blender" --background --factory-startup --python-exit-code 1 --python tools/models/pack.py -- "$1" 2>&1 | grep --line-buffered -vE '^(Blender |Read |$)|Saved: |Time: ' 
