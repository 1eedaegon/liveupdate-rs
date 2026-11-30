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
  `impl Into<Option<T>>` for an optional member, so that `T` and `None` both work.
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

## Success criteria

- A source scan finds no public struct with a public member without `#[non_exhaustive]`.
- A test builds each struct with its constructor and every setter, and finds every member set.
- The host gates, the Android checks and the consumer application's check pass; tests are written
  and seen failing first.

## Non-goals

- The enums: they are `#[non_exhaustive]` already (LU-COMPAT-4).
- The JSON: what is written and read does not change.
- Literals inside the crate, which the attribute does not refuse.
