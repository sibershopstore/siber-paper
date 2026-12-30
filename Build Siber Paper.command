#!/bin/bash
cd "$(dirname "$0")" || exit 1
if bash scripts/build-macos.sh 2>&1 | tee build.log; [ "${PIPESTATUS[0]}" -eq 0 ]; then
  echo "BUILD OK"
else
  echo "BUILD FAILED. See build.log."
fi
