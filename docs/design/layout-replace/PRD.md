# Layout replace PRD

## Problem

liveactivity adds `replace_layout`: another layout for a layout activity that runs. To liveupdate a
replace is one more `update(id, snapshot)` of a schema-2 activity, whose snapshot may be of another
style than the one before (progress to big text, say). A pushed replace comes through the layer member
`liveupdate.layer`, and the layer answers what it did with `push::outcome`.

The event store takes the commands `start`, `update` and `end` alone. A layer's `replace` is refused:
the AAR logs it and stores nothing, and the crate would refuse a batch that held one. So a layer
reports a replace as an update, and the application cannot tell the two apart.

The liveactivity-rs session asked on 2026-12-05 for a review of the update of another style, and for the
command. The owner asked for both, through 1.x.

## Review

These were read in the code at 1.0.4. None of them keeps the style, the template or the channel of a
schema-2 activity from its start:

- the lifecycle's `fits`, `kept` and the record's `template`;
- the renderer's build of each post;
- the foreground service's notification;
- the watch mirror and its summary;
- the Samsung Now Bar extras, the public version, the chronometer and the Wear Ongoing Activity;
- a `post_failed` retry.

A scheduled start that has not begun refuses an update with `Conflict`, and so a replace.

On a device, an update of another style had been run only in the plain placement
(`anUpdateWithAnotherStyleIsBuiltAsThatStyle`).

## Goal

- A layer's pushed replace is an event of its own.
- An update of another style is shown on a device as that style in every place where an activity is
  shown.

## Required capabilities

- **The command.** `replace` is a command of a `pushed` event, besides `start`, `update` and `end`. It is
  a layer's command: a `liveupdate` payload still has no `replace`.
  - The AAR stores a layer's answer `replace` as a `pushed` event.
  - The crate reads it back and validates it.
  - Both refuse any other command, as before.
  - The capability `pushReplace` says that the AAR stores it. An older AAR drops a `replace` without a
    word, and the crate's version does not tell a layer which AAR the host ships.
- **Device runs of another style.** An update from progress to big text shows big text:
  - in a foreground service's notification;
  - in the watch mirror;
  - in a promoted Live Update, which stays promoted where Android promotes it.

## Success criteria

- `tests/push.rs` and the device test of a layer's member are seen failing before the code changes, and
  pass after.
- The device tests of another style pass on the S23 (API 37).
- Spec rows: LU-PUSH-11 for the command; LU-V2-MODEL-3 names the new device tests.

## Out of scope

- Backporting to 0.12.x: the release workflow runs on main alone.
- liveactivity's own projection and its `style_change` check.
