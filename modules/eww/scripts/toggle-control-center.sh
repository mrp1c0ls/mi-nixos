#!/usr/bin/env bash

set -u

EWW_BIN="${EWW_BIN:-eww}"
WINDOW="monitor-center"

if ! "$EWW_BIN" ping >/dev/null 2>&1; then
  "$EWW_BIN" daemon
  sleep 0.4
fi

"$EWW_BIN" open --toggle "$WINDOW"
