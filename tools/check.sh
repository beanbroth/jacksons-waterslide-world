#!/usr/bin/env bash
cd "$(dirname "$0")/.." || exit 1
if out=$(cargo check --quiet --target wasm32-unknown-unknown 2>&1); then
  [ -n "$out" ] && echo "$out"
  echo OK
else
  echo "$out"
  exit 1
fi
