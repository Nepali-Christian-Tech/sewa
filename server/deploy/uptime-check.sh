#!/bin/sh
# Uptime check (task 1b-11), run every 5 minutes by webpresent-uptime.timer.
#
# It asks the server's health check and, only when all is well, pings a
# heartbeat URL from an outside monitoring service (for example
# healthchecks.io, which is free for a few checks). That service sends the
# alert (email, Telegram, ...) when the pings stop, so this also catches
# the whole machine being down, which a check on the machine itself
# cannot report.
#
# "All is well" means: the health check answers 200 with "status":"ok",
# and the database backups are not stale ("backup":"stale" means no backup
# for two days).
#
# Settings come from /etc/webpresent-uptime.env (never from the repository;
# the heartbeat URL is a secret):
#   HEALTH_URL=https://example.org/api/health
#   HEARTBEAT_URL=https://hc-ping.com/<your-check-id>
set -eu

: "${HEALTH_URL:?set HEALTH_URL in /etc/webpresent-uptime.env}"
: "${HEARTBEAT_URL:?set HEARTBEAT_URL in /etc/webpresent-uptime.env}"

if ! body=$(curl --fail --silent --show-error --max-time 10 "$HEALTH_URL"); then
    echo "health check did not answer 200" >&2
    exit 1
fi
case "$body" in
    *'"status":"ok"'*) ;;
    *) echo "health check not ok: $body" >&2; exit 1 ;;
esac
case "$body" in
    *'"backup":"stale"'*) echo "database backups are stale: $body" >&2; exit 1 ;;
esac

curl --fail --silent --show-error --max-time 10 --retry 2 "$HEARTBEAT_URL" > /dev/null
