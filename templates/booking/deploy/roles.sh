#!/bin/sh
# Runs once, when the database is created. The password goes through a variable, never the command line.
set -eu
psql -v ON_ERROR_STOP=1 -U "$POSTGRES_USER" -d "$POSTGRES_DB" <<'SQL'
\getenv password API_PASSWORD
ALTER ROLE booking_api LOGIN PASSWORD :'password' CONNECTION LIMIT 20;
ALTER ROLE booking_api SET statement_timeout = '5s';
SQL
