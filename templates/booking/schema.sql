-- Bookings for a business where a person attends a person: salon, clinic, workshop, studio.
-- The rules live here, so the website, the staff panel and any later app obey the same ones.

CREATE EXTENSION IF NOT EXISTS btree_gist;

-- One row: how this business works.
CREATE TABLE shop (
  only_one boolean PRIMARY KEY DEFAULT true CHECK (only_one),
  name     text NOT NULL,
  zone     text NOT NULL DEFAULT 'Europe/Madrid',
  step     interval NOT NULL DEFAULT '15 minutes',  -- a booking may start every…
  notice   interval NOT NULL DEFAULT '2 hours',     -- earliest booking and latest cancellation
  horizon  interval NOT NULL DEFAULT '60 days',
  keep     interval NOT NULL DEFAULT '2 years'      -- then names, phones and emails are erased
);

CREATE TABLE service (
  id      int GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  name    text NOT NULL,
  minutes int NOT NULL CHECK (minutes > 0),
  tidy    int NOT NULL DEFAULT 0 CHECK (tidy >= 0), -- minutes to clean up before the next client
  cents   int CHECK (cents >= 0),                   -- null: price on request
  active  boolean NOT NULL DEFAULT true
);

CREATE TABLE staff (
  id     int GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  name   text NOT NULL,
  active boolean NOT NULL DEFAULT true
);

CREATE TABLE staff_service (
  staff_id   int REFERENCES staff ON DELETE CASCADE,
  service_id int REFERENCES service ON DELETE CASCADE,
  PRIMARY KEY (staff_id, service_id)
);

-- Weekly hours in local time. A lunch break is two rows on the same day.
CREATE TABLE hours (
  staff_id int NOT NULL REFERENCES staff ON DELETE CASCADE,
  weekday  int NOT NULL CHECK (weekday BETWEEN 1 AND 7), -- 1 is Monday
  opens    time NOT NULL,
  closes   time NOT NULL CHECK (closes > opens),
  PRIMARY KEY (staff_id, weekday, opens)
);

-- Holidays, sick days, a training morning.
CREATE TABLE time_off (
  staff_id int NOT NULL REFERENCES staff ON DELETE CASCADE,
  during   tstzrange NOT NULL
);

CREATE TABLE booking (
  id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  request    uuid NOT NULL UNIQUE,                  -- sent by the form: a double tap books once
  service_id int NOT NULL REFERENCES service,
  staff_id   int NOT NULL REFERENCES staff,
  starts     timestamptz NOT NULL,
  busy       tstzrange NOT NULL,
  state      text NOT NULL DEFAULT 'booked' CHECK (state IN ('booked', 'cancelled', 'done', 'missed')),
  name       text NOT NULL,
  phone      text NOT NULL,
  email      text,
  created    timestamptz NOT NULL DEFAULT now(),
  -- Two people can press the button in the same instant. Only one of them gets the chair.
  CONSTRAINT one_client_at_a_time EXCLUDE USING gist (staff_id WITH =, busy WITH &&) WHERE (state = 'booked')
);

-- Confirmations and reminders are saved with the booking and sent afterwards, so a mail server that
-- is down never loses a booking or a message.
CREATE TABLE message (
  id         bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  booking_id uuid NOT NULL REFERENCES booking ON DELETE CASCADE,
  kind       text NOT NULL CHECK (kind IN ('confirmed', 'reminder', 'cancelled')),
  due        timestamptz NOT NULL DEFAULT now(),
  tries      int NOT NULL DEFAULT 0,
  sent       timestamptz,
  UNIQUE (booking_id, kind)
);
CREATE INDEX message_waiting ON message (due) WHERE sent IS NULL;

-- Every start still free on a day, for each person who does the service. Works in local time, so
-- the days when the clocks change are right too.
CREATE FUNCTION free_slots(p_service int, p_day date)
RETURNS TABLE (staff_id int, starts timestamptz, busy tstzrange)
LANGUAGE sql STABLE AS $$
  SELECT p.id, t.starts, tstzrange(t.starts, t.starts + make_interval(mins => s.minutes + s.tidy))
  FROM shop
  JOIN service s ON s.id = p_service AND s.active
  JOIN staff_service ss ON ss.service_id = s.id
  JOIN staff p ON p.id = ss.staff_id AND p.active
  JOIN hours h ON h.staff_id = p.id AND h.weekday = extract(isodow FROM p_day)
  CROSS JOIN LATERAL generate_series(
    (p_day + h.opens) AT TIME ZONE shop.zone,
    (p_day + h.closes) AT TIME ZONE shop.zone - make_interval(mins => s.minutes),
    shop.step
  ) AS t(starts)
  WHERE t.starts >= now() + shop.notice
    AND t.starts <= now() + shop.horizon
    AND NOT EXISTS (
      SELECT FROM booking b
      WHERE b.staff_id = p.id AND b.state = 'booked'
        AND b.busy && tstzrange(t.starts, t.starts + make_interval(mins => s.minutes + s.tidy))
    )
    AND NOT EXISTS (
      SELECT FROM time_off o
      WHERE o.staff_id = p.id
        AND o.during && tstzrange(t.starts, t.starts + make_interval(mins => s.minutes))
    )
$$;

-- Personal data does not stay for ever. The booking remains, without the person, for the statistics.
CREATE FUNCTION forget_old() RETURNS bigint
LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  WITH old AS (
    UPDATE booking SET name = '', phone = '', email = NULL FROM shop
    WHERE starts < now() - shop.keep AND booking.name <> '' RETURNING 1
  ) SELECT count(*) FROM old
$$;
REVOKE ALL ON FUNCTION forget_old() FROM PUBLIC;

-- The public API signs in as this role. A hole in the API cannot change prices, read what it does
-- not need, delete bookings or alter tables. deploy/roles.sh gives it a password.
CREATE ROLE booking_api NOLOGIN;
GRANT SELECT ON shop, service, staff, staff_service, hours, time_off, booking, message TO booking_api;
GRANT INSERT (request, service_id, staff_id, starts, busy, name, phone, email), UPDATE (state) ON booking TO booking_api;
GRANT INSERT (booking_id, kind, due), UPDATE (tries, due, sent), DELETE ON message TO booking_api;
GRANT EXECUTE ON FUNCTION forget_old() TO booking_api;
