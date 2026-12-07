#!/bin/bash
# Summarize each subagent session dir: commands, branches, cargo/gh usage
for d in /tmp/zcode-bash-NMZxeU/sess_subagent_agent_*/; do
  sid=$(basename "$d" | sed 's/sess_subagent_agent_//')
  n=$(ls "$d" 2>/dev/null | wc -l)
  [ "$n" -eq 0 ] && { echo "$sid EMPTY"; continue; }
  txt=$(cat "$d"/*.log 2>/dev/null | head -c 400000)
  branch=$(echo "$txt" | grep -oE '(On branch|fix/|feat/|refactor/|test/|docs/|ci/|chore/)[a-z0-9._/-]+' | head -2 | tr '\n' ';')
  cargo=$(grep -c 'cargo ' "$d"/*.log 2>/dev/null | awk -F: '{s+=$2} END{print s}')
  nextest=$(grep -lE 'nextest|Compiling [0-9]+|Finished' "$d"/*.log 2>/dev/null | wc -l)
  gh=$(grep -c '^gh \|\bgh pr\b' "$d"/*.log 2>/dev/null | awk -F: '{s+=$2} END{print s}')
  plans=$(echo "$txt" | grep -oE '\.artifacts/(plans|reports)/[A-Za-z0-9._-]+' | sort -u | wc -l)
  flock=$(grep -c 'flock\|lock.*held\|run-quality-gates\|memory-gate' "$d"/*.log 2>/dev/null | awk -F: '{s+=$2} END{print s}')
  pr=$(echo "$txt" | grep -cE 'gh pr |pull request|pr checks' )
  echo "$sid calls=$n cargo=$cargo gh=$gh plansRead=$plans flock=$flock pr=${pr} branch=${branch:0:70}"
done
