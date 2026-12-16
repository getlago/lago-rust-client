# Release notes for 0.1.27

This release accepts `quickbooks` as an integration customer type, in the v2
customer requests and in the v1 `CustomerIntegrationType` enum. It also includes
the other v1 changes merged since 0.1.26: presentation group keys on charges and
presentation breakdowns on customer usage. Existing `0.1` dependency requirements
can select this release on update.

The v1 changes can require source updates:

- `CustomerIntegrationType` has a `Quickbooks` variant. A match on
  `Unknown("quickbooks")` no longer applies.
- Public structs have additional fields. Update struct literals as needed.
