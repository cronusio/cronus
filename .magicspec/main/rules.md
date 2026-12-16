# Rules

## R1 — One visible change at a time

Deliver one small visible change, runnable, and wait for the user's reaction before starting the next. Never put several visible changes into one delivery.

- Applies to: all
- From: M1
- Checked by: review
- Why: the user judges the interface by using it, and a batch hides which change was wrong

## R2 — Behaviour has a test

Every feature and every fix comes with a test that fails without it.

- Applies to: all
- From: M1
- Checked by: the stack's test runner and review
- Why: the product is changed often and in small steps

## R3 — A failure is handled, not a crash

Code that runs in the product handles a failure or reports it. It never ends the program abruptly because something was assumed to succeed.

- Applies to: all
- From: M1
- Checked by: the stack's static checks
- Why: the person loses work when the program disappears
- Example: the window is assumed to open → the failure is logged and the program ends with a failure result

## R4 — Logs hold no secrets

Never write a password, a key, a token or the content of the person's files to a log or to a tracked file.

- Applies to: all
- From: M1
- Checked by: review
- Why: a log is copied into reports and read by others

## R5 — A library is justified

Add an external library only when a present need calls for it, and state the need it meets.

- Applies to: adding a library
- From: M1
- Checked by: review
- Why: each library adds build time and something to keep up to date
