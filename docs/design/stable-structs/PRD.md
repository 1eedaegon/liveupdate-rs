# Stable structs PRD

## Problem

The next release is 1.0.0. From then on a break of the public Rust API takes a major version, and
liveactivity re-exports this crate's types, so a break here is a break there too.

24 public structs have public members. A member added to one of them breaks every struct literal that
names all its members, and every pattern that does not end in `..`. Under semver that is a major
change, and minor versions added members so far: 0.5.0 and 0.6.0 one each, 0.11.0
`AndroidPresentation::watch_mirror`. The constructors
(LU-COMPAT-5) keep code that builds on them with the struct update syntax compiling, but nothing
keeps a caller from writing the whole literal.

The compatibility PRD left the structs without `#[non_exhaustive]` so that `..X::new(…)` keeps
working outside the crate. It does not: the attribute refuses a struct literal outside the crate,
with or without a base.

## Goal

A 1.x release may add a member to a public struct without breaking code written against 1.0.

## Required capabilities

- Every `pub struct` with public members is `#[non_exhaustive]`. The members stay public, to read.
- Every such struct has `with_<member>(value)` for every public member. It takes `impl Into<T>`, and
  an integer as it is, since `impl Into<u64>` takes no bare literal. An optional member's setter
  takes `impl Into<T>` too and sets `Some` of it, so `with_open_url("myapp://track")` and
  `with_progress(0.5)` compile; a caller clears the member by assigning `None` to it.
- Every variant of a public enum that has named fields is `#[non_exhaustive]`, so a minor version may
  add a field to a variant too. Each such variant has a constructor on its enum, named after it in
  snake case: `EndPolicy::after(at)`, `MetricValue::integer(value, unit)`. Outside the crate it is
  matched with `..`: `EndPolicy::After { at, .. }`.
- A variant with a single unnamed field, a newtype variant such as `IconSource::Resource(name)` or
  `PresentationStyle::Progress(style)`, is not, and has no constructor: it is built and matched as it
  is. It wraps a struct that may gain members itself, or holds a single value; another case of it is
  another variant, which the enum's own attribute already allows in a minor version.
- Every such struct can be built outside the crate: a constructor that takes what is required, or a
  default. `DriverRecord` and `ActivityRecord` had neither, and get one.
- The existing constructors and defaults stay as they are.

## Migration

`T { member: value, ..T::new(…) }` becomes `T::new(…).with_member(value)`, and a whole literal becomes
its constructor and the setters of what the constructor does not set. The tests, the examples, the
README and its tables, the native test library and the consumer application are moved over. Code
inside the crate may keep its literals.

## Options considered

| Option | Why not |
| --- | --- |
| Constructors alone, as up to 0.12 | A caller may still write the whole literal, and a member then breaks it |
| A builder type per struct | Twice the types, and a `build()` for values that are valid as soon as they exist |
| Private members with getters | Breaks every reader of a member for nothing: reading a member breaks nothing |
| Setters named after the member, without `with_` | `title(…)` reads as a getter |
| An optional member's setter that takes `impl Into<Option<T>>` | Takes `None`, but no `&str` for an `Option<String>`: every call wrote `"…".to_owned()` or `Some(…)` |
| The attribute on newtype variants too | Rust then refuses `Resource(name)` and `Resource(..)` outside the crate: a caller writes `Resource { 0: name, .. }`, for a field that would never come |

## Success criteria

- A source scan finds no public struct with a public member without `#[non_exhaustive]`.
- A test builds each struct with its constructor and every setter, and finds every member set.
- The host gates, the Android checks and the consumer application's check pass; tests are written
  and seen failing first.

## Non-goals

- Adding a variant to an enum: the enums are `#[non_exhaustive]` already (LU-COMPAT-4).
- The JSON: what is written and read does not change.
- Literals inside the crate, which the attribute does not refuse.
