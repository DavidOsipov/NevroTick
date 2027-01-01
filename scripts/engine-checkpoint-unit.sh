#!/bin/bash
# WSL unit owner retained from the C560 supervisor. The worker owns both
# compiler locks. The opaque launch name alone never authorizes a stop.
owned_show(){
 timeout 3s systemctl --user show --property=LoadState,ActiveState,SubState,MainPID,ControlPID,ControlGroup,InvocationID "$owned_name"
}
owned_absent(){
 grep -Fxq 'LoadState=not-found' "$1" && grep -Fxq 'ActiveState=inactive' "$1" &&
 grep -Fxq 'SubState=dead' "$1" && grep -Fxq 'MainPID=0' "$1" &&
 grep -Fxq 'ControlPID=0' "$1" && grep -Fxq 'ControlGroup=' "$1" && grep -Fxq 'InvocationID=' "$1"
}
owned_group_exists(){ test -d "/sys/fs/cgroup$owned_group"; }
owned_matches(){
 test -n "$owned_invocation" && test -n "$owned_group" &&
 grep -Fxq "InvocationID=$owned_invocation" "$1" && grep -Fxq "ControlGroup=$owned_group" "$1" &&
 grep -Fxq "MainPID=$owned_main" "$1" &&
 grep -Fxq 'LoadState=loaded' "$1" && owned_group_exists
}
owned_retired(){
 test -n "$owned_invocation" && test -n "$owned_group" &&
 grep -Fxq 'ActiveState=inactive' "$1" && grep -Fxq 'SubState=dead' "$1" &&
 grep -Fxq 'MainPID=0' "$1" && grep -Fxq 'ControlPID=0' "$1" &&
 grep -Fxq 'ControlGroup=' "$1" && ! owned_group_exists &&
 (grep -Fxq 'InvocationID=' "$1" || grep -Fxq "InvocationID=$owned_invocation" "$1")
}
owned_wait_retired(){
 local destination="$1" observation
 for observation in 1 2 3; do
  if owned_show > "$destination" && owned_retired "$destination"; then return 0; fi
  sleep 0.2
 done
 return 125
}
owned_stop(){ timeout 12s systemctl --user stop "$owned_name"; }
owned_stop_if_current(){
 local current="$1"
 if ! owned_show >"$current" || ! owned_matches "$current"; then
  printf '%s\n' 'Stop withheld: original live invocation not confirmed.'
  return 125
 fi
 owned_stop
}
# Release the child only after the last observation has been checked. A
# partially written systemctl report is never a readiness signal.
owned_confirm(){
 local expected='14min 50s' owned_record="${1:-$owned_record}"
 if test "$budget" = 20; then expected=20s; fi
 grep -Fxq "RuntimeMaxUSec=$expected" "$owned_record.budget" &&
 grep -Fxq "InvocationID=$owned_invocation" "$owned_record.budget" &&
 cmp -- "$owned_record.effective" "$packet/expected-effective" &&
 owned_show >"$owned_record.effective-owner" && owned_matches "$owned_record.effective-owner" &&
 grep -Fxq 'ActiveState=active' "$owned_record.effective-owner" &&
 grep -Fxq 'SubState=running' "$owned_record.effective-owner" &&
 printf '%s %s %s %s\n' "$owned_invocation" "$owned_group" "$owned_main" "$budget" >"$owned_record.confirmed" &&
 mv -T -- "$owned_record.confirmed" "$owned_record.ready"
}
# Take fresh kernel and manager observations for each phase. Keep the
# original observations when rechecking after preparation.
owned_observe(){
 local phase="$1" field value
 for field in memory.max memory.swap.max pids.max cpu.max; do
  value="$(cat "/sys/fs/cgroup$owned_group/$field")" || return 125
  printf '%s %s\n' "$field" "$value" || return 125
 done >"$phase.effective" || return 125
 awk '/^Cpus_allowed_list:/{print}' "/proc/$owned_main/status" >>"$phase.effective" &&
 awk '/^Max file size[[:space:]]+/{print "file_size_limit " $4 " " $5}' "/proc/$owned_main/limits" >>"$phase.effective" &&
 timeout 3s systemctl --user show --property=RuntimeMaxUSec,ExecMainStartTimestampMonotonic,InvocationID "$owned_name" >"$phase.budget" &&
 owned_confirm "$phase"
}
owned_cleanup(){
 local primary="$1" stop_code=0
 trap - EXIT
 trap '' HUP INT TERM
 set +e
 test "$primary" != 0 || primary=125
 printf 'primary=%s\nunit=%s\ninvocation=%s\n' "$primary" "$owned_name" "$owned_invocation" >"$owned_record.guard-failure"
 owned_stop_if_current "$owned_record.guard-before-stop" >"$owned_record.guard-stop" 2>&1 || stop_code=$?
 printf 'stop_result=%s\n' "$stop_code" >>"$owned_record.guard-failure"
 if test "$owned_waited" = 0 && test -n "$owned_pid"; then
  wait "$owned_pid"; owned_code=$?; owned_waited=1
 fi
 printf 'client_waited=%s\nclient_exit=%s\n' "$owned_waited" "$owned_code" >>"$owned_record.guard-failure"
 if test "$owned_waited" = 1 && owned_wait_retired "$owned_record.guard-terminal"; then
  printf 'owned unit retired; attempt incomplete\n' >>"$owned_record.guard-failure"
 else
  printf 'retirement unresolved; no dependent dispatch\n' >>"$owned_record.guard-failure"
 fi
 timeout 5s journalctl --user --no-pager --unit="$owned_name" --output=short-unix >"$owned_record.guard-unit" 2>&1
 exit "$primary"
}
owned_unit(){
 owned_name="$1"; owned_record="$2"; shift 2
 owned_pid=; owned_group=; owned_invocation=; owned_waited=0; owned_code=125
 owned_show >"$owned_record.before" || return 125
 owned_absent "$owned_record.before" || return 125
 trap 'owned_cleanup "$?"' EXIT
 trap 'exit 129' HUP
 trap 'exit 130' INT
 trap 'exit 143' TERM
 /usr/bin/python3.12 -IB -c 'import time;print(time.monotonic_ns())' >"$owned_record.outer-start" || exit 125
 "$@" >"$owned_record.log" 2>&1 & owned_pid=$!
 local candidate identity mainpid
 while kill -0 "$owned_pid" 2>/dev/null; do
  owned_sample || exit 125
  if test -z "$owned_invocation"; then
   if owned_show >"$owned_record.discover"; then
    candidate="$(sed -n 's/^ControlGroup=//p' "$owned_record.discover")"
    identity="$(sed -n 's/^InvocationID=//p' "$owned_record.discover")"
    mainpid="$(sed -n 's/^MainPID=//p' "$owned_record.discover")"
    if [[ "$candidate" == /user.slice/*/"$owned_name" && "$identity" =~ ^[0-9a-f]{32}$ && "$identity" != 00000000000000000000000000000000 && "$mainpid" =~ ^[1-9][0-9]*$ ]] &&
       grep -Fxq 'LoadState=loaded' "$owned_record.discover" && test -d "/sys/fs/cgroup$candidate"; then
     owned_group="$candidate"; owned_invocation="$identity"; owned_main="$mainpid"
     cp -- "$owned_record.discover" "$owned_record.live" || exit 125
     printf '%s\n' "$owned_group" >"$owned_record.cgroup" || exit 125
     printf '%s\n' "$owned_invocation" >"$owned_record.invocation" || exit 125
     # Start reports the original invocation before exec has set affinity.
     # Keep cleanup ownership now. Sample effective limits only once running.
     local attempt snapshot
     for attempt in 1 2 3 4 5 6; do
      snapshot="$owned_record.activation-$attempt"
      owned_show >"$snapshot" && owned_matches "$snapshot" &&
       grep -Fxq "MainPID=$mainpid" "$snapshot" || exit 125
      if grep -Fxq 'ActiveState=active' "$snapshot" &&
        grep -Fxq 'SubState=running' "$snapshot"; then break; fi
      grep -Fxq 'ActiveState=activating' "$snapshot" &&
       grep -Fxq 'SubState=start' "$snapshot" && test "$attempt" -lt 6 || exit 125
      owned_sample || exit 125
      sleep 0.05 || exit 125
     done
     printf '%s\n' "$budget" >"$owned_record.requested" || exit 125
     owned_observe "$owned_record" || exit 125
    fi
   fi
  elif [[ -f "$packet/request-run" && ! -e "$packet/run.ready" ]]; then
   cmp -- "$packet/request-run" "$owned_record.invocation" && owned_sample &&
    owned_observe "$packet/run" || exit 125
  fi
  if test -z "$owned_invocation"; then sleep 0.2; else sleep 1; fi
 done
 owned_code=0; wait "$owned_pid" || owned_code=$?; owned_waited=1
 owned_wait_retired "$owned_record.terminal" || exit 125
 printf '%s absent; invocation %s\n' "/sys/fs/cgroup$owned_group" "$owned_invocation" >"$owned_record.retired" || exit 125
 /usr/bin/python3.12 -IB -c 'import time;print(time.monotonic_ns())' >"$owned_record.outer-stop" || exit 125
 trap - EXIT HUP INT TERM
 return "$owned_code"
}

# Keep the headroom guard outside the service throughout startup and exit.
owned_sample(){
 local free mem tmp wsl
 free=$(timeout 4s df -B1 --output=avail "$PWD" | tail -1) || return 125
 mem=$(awk '/MemAvailable:/{print $2}' /proc/meminfo) || return 125
 tmp=$(timeout 4s df -B1 --output=avail /dev/shm | tail -1) || return 125
 wsl=$(timeout 4s df -B1 --output=avail /mnt/wsl | tail -1) || return 125
 printf '%s %s %s %s %s\n' "$(date +%s)" "$free" "$mem" "$tmp" "$wsl" >> "$owned_record.samples" &&
 test "$free" -ge 5368709120 && test "$mem" -ge 1800000 &&
 test "$tmp" -ge 4294967296 && test "$wsl" -ge 4294967296
}

# Only the fixed service client can reach the one-shot child entry point.
# Sourcing the functions for fault controls does not start a unit.
if [[ ${BASH_SOURCE[0]} == "$0" ]]; then
 set -euo pipefail
 umask 077
 [[ $# == 3 && $1 =~ ^(probe|run)$ && $2 == /* && $3 =~ ^[0-9a-f]{16}$ ]] || exit 125
 packet="$2"; unit="nv-ke-$3.service"; budget=890
 if [[ $1 == probe ]]; then
  [[ "$packet" == /tmp/nevrotick-ke-probe.* ]] || exit 125
  budget=20
 else
  [[ "$packet" == "$HOME/.local/share/nevrotick/engine-ke-checkpoint-supervisor" ]] || exit 125
 fi
 [[ -f "$packet/reservation" && ! -L "$packet" ]] || exit 125
 mkdir -- "$packet/owner-started"
 printf '%s\n' 'memory.max 4294967296' 'memory.swap.max 0' 'pids.max 128' 'cpu.max 400000 100000' \
  $'Cpus_allowed_list:\t0-3' 'file_size_limit 268435456 268435456' >"$packet/expected-effective"
 owned_unit "$unit" "$packet/unit" timeout -k 5s "$((budget+20))s" \
  systemd-run --user --quiet --wait --pipe --collect --service-type=exec \
  --unit="$unit" --working-directory="$PWD" -p RuntimeMaxSec="$budget" \
  -p CPUAffinity=0-3 -p CPUQuota=400% -p MemoryMax=4G -p MemorySwapMax=0 \
  -p TasksMax=128 -p UMask=0077 -p LimitCORE=1 -p LimitFSIZE=268435456 \
  -p TimeoutStopSec=5 -p Restart=no -- /usr/bin/python3.12 -IB \
  scripts/supervise-engine-checkpoint.py --inside "$1" "$packet" "$3"
fi
