# Release notes for 0.1.28

This release adds the v2 entitlement pagination and value types. The plan and
contract entitlement collections have an optional cursor `meta`, and
`lago_types::v2` has the create and value input types of the current v2
entitlement routes. The contract entitlement list and object read the
`contract_entitlements` and `contract_entitlement` keys that the API sends, and
still accept the earlier keys.

Existing fields and types are kept. `PlanEntitlementsCollection` and
`ContractEntitlementsCollection` have a new `meta` field: a struct literal of
either type needs it, or `..Default::default()`. The contract entitlement types
now write the `contract_entitlements` and `contract_entitlement` keys.
Existing `0.1` dependency requirements can select this release on update.

No crate is published by this PR.
