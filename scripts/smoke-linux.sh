#!/usr/bin/env bash
# Launch the real executable or AppRun on a virtual X display. Fail promptly
# if it crashes, and check that a visible native window stays alive.
set -euo pipefail
test "$#" -eq 1
export LIBGL_ALWAYS_SOFTWARE=1
exec xvfb-run -a bash -euo pipefail -c '
  "$1" &
  app_pid=$!
  trap "kill $app_pid 2>/dev/null || true" EXIT
  window=""
  for attempt in $(seq 1 50); do
    if ! kill -0 "$app_pid" 2>/dev/null; then
      wait "$app_pid" || status=$?
      echo "RustyCalculator exited before opening a window: ${status:-0}" >&2
      exit 1
    fi
    window=$(xdotool search --onlyvisible --name "^RustyCalculator$" 2>/dev/null || true)
    if [ -n "$window" ]; then break; fi
    sleep 0.5
  done
  test -n "$window"
  sleep 2
  kill -0 "$app_pid"
  echo "Native RustyCalculator window: $window"
' _ "$1"
