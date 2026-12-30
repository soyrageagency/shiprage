# Bookings

`templates/booking` is tested for what usually goes wrong: ten people pressing the button at once, the day
the clocks change, a double tap, a mail server that is down, somebody guessing another person's
booking. Keep those tests.

## Ask

| Question | Where it goes |
|---|---|
| Which services, how long, what price, any cleaning time after? | `service` |
| Who does each one? May the client choose the person? | `staff_service`, the form |
| Hours of each person, lunch break, holidays already known | `hours`, `time_off` |
| How late may someone book or cancel? How far ahead? | `shop.notice`, `shop.horizon` |
| What happens with people who do not come? | Reminder, deposit, limit |
| Who looks at the diary, on which device, and who may change it? | Staff panel |
| How long do you need to keep the data? | `shop.keep` |

A trade with other rules changes the schema, not only the words. A restaurant fills tables by number of
people and shifts; a workshop receives a car and frees the lift later; a class has places. Draw the
rule as a constraint first.

## The screen

Service, person, day, time, name. One question on screen at a time on a phone, all visible on a computer.

- Start with the first free time, already offered: "Tomorrow at 10:30 with Ana". Most people take it.
- Show only days with something free. Never a grid of grey cells.
- Name and phone. Email only for the confirmation. No account, ever, to book a haircut.
- After `taken`, keep everything typed and offer the nearest times.
- The confirmation says what, who, when, where, how to cancel and until when. Add the calendar file.
- Without JavaScript or network, the phone number is there.

## The staff panel

Their day on one screen, on the phone they have in the pocket. Add a booking made by phone, move it, mark
"did not come", block a morning. Sign-in with Better Auth, sign-up closed, and its own database role.
Every query filters by what that person may see, and a test proves it.

## Before launch

Import the appointments already written on paper. For one week, use both. Nobody forgives a lost booking.
