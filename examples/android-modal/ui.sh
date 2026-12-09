#!/bin/sh
set -eu

serial=$1
command=$2
dump_file=target/ui-dump.xml
mkdir -p target

dump() {
  adb -s "$serial" shell uiautomator dump /sdcard/window.xml >/dev/null
  adb -s "$serial" exec-out cat /sdcard/window.xml > "$dump_file"
}

case "$command" in
  dump)
    dump
    cat "$dump_file"
    ;;
  state)
    dump
    grep -o "text=\"[^\"]*\"" "$dump_file" | sed "s/^text=\"//; s/\"$//" | grep -v "^$" | sort -u
    ;;
  tap)
    label=$3
    dump
    node=$(tr ">" "\n" < "$dump_file" | grep "text=\"$label\"" | head -1)
    if [ -z "$node" ]; then
      echo "no node with text: $label" >&2
      exit 1
    fi
    bounds=$(printf "%s\n" "$node" | grep -o "bounds=\"[^\"]*\"" | head -1 | sed "s/bounds=\"//; s/\"$//")
    coords=$(printf "%s\n" "$bounds" | sed "s/[^0-9]/ /g")
    set -- $coords
    if [ "$#" -ne 4 ]; then
      echo "cannot parse bounds: $bounds" >&2
      exit 1
    fi
    cx=$(( ($1 + $3) / 2 ))
    cy=$(( ($2 + $4) / 2 ))
    adb -s "$serial" shell input tap "$cx" "$cy"
    echo "tapped $label at $cx $cy ($bounds)"
    ;;
  *)
    echo "usage: $0 SERIAL dump|state|tap LABEL" >&2
    exit 2
    ;;
esac
