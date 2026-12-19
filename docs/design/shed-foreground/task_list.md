# Task list

- [x] Found on the S23: an attach right after a burst stayed without `FLAG_FOREGROUND_SERVICE` (PRD).
- [x] PRD, architecture, system design and technical design.
- [x] Spec row LU-FGS-11.
- [x] The device test, seen failing in CI's emulator: the attach after a burst never became the service's (30 s).
- [x] `LiveUpdateForeground`: the check after each post through a service; the test passes.
- [x] Review. Taken from it: a newer revision shown is never replaced by an older one; a service that
  Android says left the foreground by its own `stopForeground` is not put back; a failing binder call on
  the main looper ends the looking instead of throwing; a test for a detach before the look; the docs say
  when a repost alerts.
- [x] Format, lint, the AAR's unit tests, the emulator suite (API 37), spec coverage: CI on PR #63.
