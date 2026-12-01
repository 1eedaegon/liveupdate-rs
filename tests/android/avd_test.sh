#!/bin/sh
# Checks `avd.sh start` against a fake SDK: an emulator that boots, one that never does, an adb that is asked
# and never answers, which kept CI's emulator job waiting an hour on 2026-12-01, and a system that never takes
# a setting. Each start ends within its time: the serial when Android booted, and why it did not otherwise.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/liveupdate-avd.XXXXXX")
trap 'rm -rf "$work"' EXIT HUP INT TERM

# A fake SDK whose adb answers getprop with $1: "1" (booted), "0" (booting), "hang" (never answers), or
# "busy" (booted, and never answers a setting).
sdk() {
  dir=$work/$1
  mkdir -p "$dir/sdk/platform-tools" "$dir/sdk/emulator" "$dir/avd"
  : >"$dir/avd/test.ini"
  printf '#!/bin/sh\nsleep 5\n' >"$dir/sdk/emulator/emulator"
  cat >"$dir/sdk/platform-tools/adb" <<EOF
#!/bin/sh
case "\$*" in
  devices) echo "List of devices attached" ;;
  *"getprop sys.boot_completed"*) [ "$1" = hang ] && exec sleep 600; [ "$1" = busy ] && echo 1 || echo "$1" ;;
  *"settings put"*) case "$1" in hang|busy) exec sleep 600 ;; esac ;;
  *) [ "$1" = hang ] && exec sleep 600; true ;;
esac
EOF
  chmod +x "$dir/sdk/emulator/emulator" "$dir/sdk/platform-tools/adb"
  echo "$dir"
}

# Runs `avd.sh start test` on the fake SDK $1 with BOOT_TIMEOUT $2; sets its output, status and how long it
# took. A start that never ends is ended after a minute, where `timeout` exists, and fails below.
start() {
  dir=$1
  guard=
  command -v timeout >/dev/null 2>&1 && guard="timeout 60"
  began=$(date +%s)
  output=$(ANDROID_SDK_ROOT="$dir/sdk" ANDROID_AVD_HOME="$dir/avd" TMPDIR="$dir" BOOT_TIMEOUT=$2 ADB_TIMEOUT=1 \
    $guard sh "$root/tests/android/avd.sh" start test 5590 2>&1) && status=0 || status=$?
  took=$(($(date +%s) - began))
}

fail() { echo "avd: $*" >&2; exit 1; }

start "$(sdk 1)" 6
[ "$status" = 0 ] || fail "a booted emulator did not start: $output"
case $output in *serial=emulator-5590*) ;; *) fail "a booted emulator printed no serial: $output" ;; esac

start "$(sdk 0)" 4
[ "$status" != 0 ] || fail "an emulator that never booted started"
case $output in *"did not boot"*) ;; *) fail "an emulator that never booted was not reported: $output" ;; esac
[ "$took" -le 15 ] || fail "an emulator that never booted was waited for ${took}s, with BOOT_TIMEOUT 4"

start "$(sdk hang)" 4
[ "$status" != 0 ] || fail "an emulator whose adb never answers started"
case $output in *"did not boot"*) ;; *) fail "an emulator whose adb never answers was not reported: $output" ;; esac
[ "$took" -le 15 ] || fail "an adb that never answers was waited for ${took}s, with BOOT_TIMEOUT 4"

start "$(sdk busy)" 4
[ "$status" != 0 ] || fail "an emulator that never took a setting started"
case $output in *"did not take window_animation_scale 0"*) ;; *) fail "a setting not taken was not reported: $output" ;; esac
[ "$took" -le 20 ] || fail "a setting that is never taken was waited for ${took}s"

echo "avd: a start ends within its time, booted or not, whether adb answers or not"
