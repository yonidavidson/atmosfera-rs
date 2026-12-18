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

# Present-weather codes are matched against the original archive by station and exact UTC minute.
args='data=tmpf&data=dwpf&data=relh&data=drct&data=sknt&data=p01i&data=alti&data=mslp&data=feel&data=wxcodes'
base='https://mesonet.agron.iastate.edu/cgi-bin/request/asos.py'
end='tz=Etc%2FUTC&format=onlycomma&report_type=3'
ids='station=JFK&station=LLBG&station=LLHA&station=EGLL&station=BIRK&station=WSSS&station=RJTT&station=OMDB&station=LOWI&station=TJSJ'
if [ ! -s web/data/weather.csv ]; then
  curl -fsSL --retry 2 "$base?$ids&$args&year1=2024&month1=7&day1=1&year2=2024&month2=7&day2=15&$end" |
    awk -F, 'BEGIN{print "station,valid,wxcodes"} NR>1 && $12 != "M" {print $1","$2","$12}' |
    LC_ALL=C sort -r | sed -e 's/\r$//' >web/data/weather.csv.tmp
  mv web/data/weather.csv.tmp web/data/weather.csv
fi
if [ ! -s web/data/BIRK-winter.csv ]; then
  curl -fsSL --retry 2 "$base?station=BIRK&$args&year1=2024&month1=1&day1=1&year2=2024&month2=3&day2=1&$end" |
    awk -F, 'NR==1 || (substr($2,1,10)>="2024-01-11" && substr($2,1,10)<="2024-01-21")' >web/data/BIRK-winter.csv.tmp
  mv web/data/BIRK-winter.csv.tmp web/data/BIRK-winter.csv
fi
