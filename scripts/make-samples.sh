#!/bin/sh
# Regenerate the sample GIFs in docs/media from real runs against the store.
# Every sample is a short read-only operation: nothing here saves or deletes.
set -eu

BIN="${BIN:-bigcommerce-admin-ui-mcp}"
OUT="${OUT:-docs/media}"
mkdir -p "$OUT"

finish() {
  name="$1"
  dir=$("$BIN" session stop 2>/dev/null | sed -n 's/.*"dir": "\([^"]*\)".*/\1/p')
  [ -n "$dir" ] || { echo "no run folder for $name"; return 0; }
  video="$dir/video.mp4"
  [ -f "$video" ] || { echo "no video for $name"; return 0; }
  # The last seconds are the settled page: the screencast's early frames are
  # the loading state, which is honest but useless as a sample.
  ffmpeg -y -v error -sseof -3 -i "$video" \
    -t 12 -vf "fps=6,scale=640:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=64[p];[b][p]paletteuse=dither=bayer:bayer_scale=3" \
    -loop 0 "$OUT/$name.gif"
  if command -v gifsicle >/dev/null 2>&1; then
    gifsicle -O3 --lossy=100 -o "$OUT/$name.gif" "$OUT/$name.gif"
  fi
  printf '%-28s %s\n' "$name.gif" "$(du -h "$OUT/$name.gif" | cut -f1)"
  rm -rf "$dir"
}

export BC_RECORD=1

BC_SESSION_LABEL=sample-browse-products "$BIN" goto /manage/products >/dev/null 2>&1
BC_SESSION_LABEL=sample-browse-products "$BIN" page --mode elements --max 40 >/dev/null 2>&1
finish browse-products

BC_SESSION_LABEL=sample-filter-products "$BIN" goto /manage/products >/dev/null 2>&1
BC_SESSION_LABEL=sample-filter-products "$BIN" type "sample" --text "Filter by Keyword" >/dev/null 2>&1
BC_SESSION_LABEL=sample-filter-products "$BIN" click --text "Filter" >/dev/null 2>&1
finish filter-products

BC_SESSION_LABEL=sample-open-add-product "$BIN" goto /manage/products/add >/dev/null 2>&1
BC_SESSION_LABEL=sample-open-add-product "$BIN" page --mode elements --max 30 >/dev/null 2>&1
finish open-add-product

BC_SESSION_LABEL=sample-customers "$BIN" goto /manage/customers >/dev/null 2>&1
BC_SESSION_LABEL=sample-customers "$BIN" query "table tbody tr" --limit 5 >/dev/null 2>&1
finish customers-list
