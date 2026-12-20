#!/bin/sh
set -eu

if ! command -v selinuxenabled >/dev/null 2>&1 || ! selinuxenabled; then
    exit 0
fi

command -v semanage >/dev/null 2>&1 || {
    printf '%s\n' 'Outpost SELinux installation requires semanage.' >&2
    exit 1
}
command -v restorecon >/dev/null 2>&1 || {
    printf '%s\n' 'Outpost SELinux installation requires restorecon.' >&2
    exit 1
}

apply_context() {
    type=$1
    expression=$2
    if semanage fcontext -a -t "$type" "$expression" 2>/dev/null; then
        return
    fi
    semanage fcontext -m -t "$type" "$expression"
}

# Reuse the operating system's display-manager policy. Outpost does not install
# allow rules, allocate MLS/MCS labels, or alter administrator user mappings.
apply_context xdm_exec_t /usr/local/sbin/outpost-login-manager
apply_context xdm_var_run_t '/run/outpost(/.*)?'
apply_context xdm_var_lib_t '/var/lib/outpost-greeter(/.*)?'

restorecon -RF /usr/local/sbin/outpost-login-manager /var/lib/outpost-greeter
if [ -e /run/outpost ]; then
    restorecon -RF /run/outpost
fi
