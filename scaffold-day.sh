#!/usr/bin/env bash

if [[ -z ${SESSION} ]]; then
  echo "SESSION must be set"
  exit 1
fi

DAY=$(date +"%-d")
PREVIOUS_DAY=$((DAY-1))
BASEPATH="./src/day${DAY}"

if [[ -d "${BASEPATH}" ]] && [[ -f "${BASEPATH}/mod.rs" ]]; then
  echo "Day already scaffolded"
  exit 0
fi

set -x
if [[ "${PREVIOUS_DAY}" == 0 ]]; then

  sed -i "" "1s/^/mod day${DAY};\n\n/" ./src/main.rs
  sed -i "" "s/let start = Instant::now();/let start = Instant::now();\n    day!(${DAY});/" ./src/main.rs
else
  sed -i "" "s/mod day${PREVIOUS_DAY};/mod day${PREVIOUS_DAY};\nmod day${DAY};/" ./src/main.rs
  sed -i "" "s/day!(${PREVIOUS_DAY});/day!(${PREVIOUS_DAY});\n    day!(${DAY});/" ./src/main.rs
fi

mkdir "${BASEPATH}"
cp mod.rs.tmpl "${BASEPATH}/mod.rs"

curl -so "${BASEPATH}/input.txt" \
  --cookie session="${SESSION}" \
  "https://adventofcode.com/2026/day/${DAY}/input"
