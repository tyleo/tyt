# Restores the headset after an off-face run, and watches a run so that the
# headset restores itself once the run stops renewing its lease. The first
# argument names the mode, and the rest follow the order below. The headset
# shell takes this script between single quotes, so it holds none.

set -o pipefail

mode=$1 package=$2 models=$3 properties=$4 lease=$5 lapse=$6 token=$7

# The whole seconds since the headset started.
seconds() {
	cut -d . -f 1 /proc/uptime
}

# Whether $1 is a whole number.
number() {
	case $1 in
	"" | *[!0-9]*) return 1 ;;
	esac
}

# Stops the app, empties its properties, shows the hidden baked files, and
# lets the headset sleep. Tries each step, and clears the lease only when
# every step succeeds.
restore() {
	failed=
	am force-stop "$package" || failed=1
	getprop | while IFS= read -r line; do
		case $line in
		"[$properties"*"]: []") ;;
		"[$properties"*)
			name=${line%%]*}
			setprop "${name#?}" "" || exit 1
			;;
		esac
	done || failed=1
	find "$models" -name "*.bake.hidden" | while IFS= read -r hidden; do
		mv "$hidden" "${hidden%.hidden}" || exit 1
	done || failed=1
	setprop debug.oculus.guardian_pause 0 || failed=1
	am broadcast -a com.oculus.vrpowermanager.automation_disable >/dev/null || failed=1
	[ -z "$failed" ] && setprop "$lease" ""
}

# Hides the baked files under the models until a restore shows them.
hide() {
	find "$models" -name "*.bake" | while IFS= read -r baked; do
		mv "$baked" "$baked.hidden" || exit 1
	done
}

# Renews the lease of the run that holds the token.
beat() {
	now=$(seconds) && number "$now" && setprop "$lease" "$token $now"
}

# Prints the seconds since the lease was renewed, or nothing when no run
# holds it.
age() {
	held=$(getprop "$lease") || exit 1
	[ -n "$held" ] || exit 0
	now=$(seconds)
	renewed=${held#* }

	if ! number "$now" || ! number "$renewed"; then
		echo "the lease reads \"$held\"" >&2
		exit 1
	fi

	echo $((now - renewed))
}

# Takes the lease and checks it every 2 seconds. Ends once another run takes
# the lease or this run clears it. Restores the headset first once the run
# leaves the lease unrenewed for over $lapse seconds, or it cannot be read.
watch() {
	beat || exit 1

	while sleep 2; do
		held=$(getprop "$lease") || break
		[ "${held%% *}" = "$token" ] || exit 0
		now=$(seconds)
		renewed=${held#* }

		if number "$now" && number "$renewed" && [ $((now - renewed)) -le "$lapse" ]; then
			continue
		fi

		break
	done

	restore
}

"$mode"
