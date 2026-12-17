#!/usr/bin/env bash
set -euo pipefail
# Snapshot regular METAR reports (no specials) in UTC. Preserve missing values.
mkdir -p web/data
for id in JFK LLBG LLHA EGLL BIRK WSSS RJTT OMDB LOWI TJSJ LGA EWR; do
    file="web/data/$id.csv"
    [ -s "$file" ] && continue
    curl --fail --retry 2 --max-time 100 -sSL "https://mesonet.agron.iastate.edu/cgi-bin/request/asos.py?station=$id&data=tmpf&data=dwpf&data=relh&data=drct&data=sknt&data=p01i&data=alti&data=mslp&data=feel&year1=2024&month1=7&day1=1&year2=2024&month2=7&day2=15&tz=Etc%2FUTC&format=onlycomma&report_type=3" -o "$file.tmp"
    grep -q "^$id," "$file.tmp" && mv "$file.tmp" "$file"
    sleep 1
done
