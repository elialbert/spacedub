#!/bin/sh
# Prepare a record for the desk's tape input.
#
#   prepare-tape.sh FILE [--stems]
#
# Writes reference/tape/mix.wav: FILE as 48 kHz stereo. With --stems it also
# splits the record with demucs (see spec.md section 4) into drums.wav,
# bass.wav, vocals.wav and other.wav, each 48 kHz stereo. When all four
# stems are there the engine plays them on four strips; otherwise it plays
# mix.wav on one. Restart the engine afterwards.
#
# reference/ is gitignored: records are copyrighted and stay out of the repo.
set -e
root=$(cd "$(dirname "$0")/.." && pwd)
src=$1
[ -f "$src" ] || { echo "usage: prepare-tape.sh FILE [--stems]" >&2; exit 1; }
dest="$root/reference/tape"
mkdir -p "$dest"
conv() {
  ffmpeg -hide_banner -loglevel error -nostdin -y -i "$1" -map 0:a:0 \
    -af aresample=resampler=soxr:precision=28 -ar 48000 -ac 2 -c:a pcm_s24le "$2"
}
conv "$src" "$dest/mix.wav"
echo "wrote $dest/mix.wav"
if [ "$2" = "--stems" ]; then
  work=$(mktemp -d)
  trap 'rm -rf "$work"' EXIT
  demucs -n htdemucs -o "$work" "$dest/mix.wav"
  for n in drums bass vocals other; do
    conv "$work/htdemucs/mix/$n.wav" "$dest/$n.wav"
    echo "wrote $dest/$n.wav"
  done
fi
