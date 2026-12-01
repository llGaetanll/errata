#!/bin/sh
common=$(git rev-parse --path-format=absolute --git-common-dir)
touch "$(dirname "$common")/.agents/STOP"
echo "the controller stops after the current turn"
