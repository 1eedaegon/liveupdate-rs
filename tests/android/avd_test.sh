#!/bin/sh
# Checks `avd.sh start` against a fake SDK: an emulator that boots, one that never does, and an adb that is
# asked and never answers, which kept CI's emulator job waiting an hour on 2026-12-01. Each start ends within
# its time: the serial when Android booted, "did not boot" otherwise.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/liveupdate-avd.XXXXXX")
trap 'rm -rf "$work"' EXIT HUP INT TERM

# A fake SDK whose adb answers getprop with $1: "1" (booted), "0" (booting), or "hang" (never answers).
sdk() {
  dir=$work/$1
  mkdir -p "$dir/sdk/platform-tools" "$dir/sdk/emulator" "$dir/avd"
  : >"$dir/avd/test.ini"
  printf '#!/bin/sh\nsleep 30\n' >"$dir/sdk/emulator/emulator"
  cat >"$dir/sdk/platform-tools/adb" <<EOF
#!/bin/sh
case "\$*" in
  devices) echo "List of devices attached" ;;
  *"getprop sys.boot_completed"*) [ "$1" = hang ] && exec sleep 600; echo "$1" ;;
  *) [ "$1" = hang ] && exec sleep 600; true ;;
esac
EOF
  chmod +x "$dir/sdk/emulator/emulator" "$dir/sdk/platform-tools/adb"
  echo "$dir"
}

# Runs `avd.sh start test` on the fake SDK $1 with BOOT_TIMEOUT $2; prints its output and how long it took.
start() {
  dir=$1
  began=$(date +%s)
  output=$(ANDROID_SDK_ROOT="$dir/sdk" ANDROID_AVD_HOME="$dir/avd" TMPDIR="$dir" BOOT_TIMEOUT=$2 ADB_TIMEOUT=1 \
    sh "$root/tests/android/avd.sh" start test 5590 2>&1) && status=0 || status=$?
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

echo "avd: a start ends within its time, booted or not, whether adb answers or not"
