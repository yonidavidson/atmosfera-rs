#!/usr/bin/env bash
# Five complete calendar years prior to the retrospective experiment.
set -eu
mkdir -p target/history
for id in JFK LLBG LLHA EGLL BIRK WSSS RJTT OMDB LOWI TJSJ; do
    f="target/history/$id.csv"
    [ -s "$f" ] && continue
    curl --fail --max-time 180 --retry 2 -sSL "https://mesonet.agron.iastate.edu/cgi-bin/request/asos.py?station=$id&data=tmpf&year1=2019&month1=1&day1=1&year2=2024&month2=1&day2=1&tz=Etc%2FUTC&format=onlycomma&report_type=3" -o "$f.tmp"
    grep -q "^$id," "$f.tmp" && mv "$f.tmp" "$f"
    sleep 3
done
