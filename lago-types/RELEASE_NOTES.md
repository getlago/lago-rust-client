# Release notes for 0.1.26

This release adds native API v2 types. It also includes v1 changes merged since
0.1.25. Existing `0.1` dependency requirements can select this release on update.

The v1 changes include changes that can require source updates:

- Fixed-charge `units` values use decimal strings instead of floating-point numbers.
- Public structs have additional fields. Update struct literals as needed.
- Enums have additional variants, including unknown-value fallbacks on some types.
  Update exhaustive matches as needed.

Check the full changes since 0.1.25 before upgrading. No crate is published by this PR.
