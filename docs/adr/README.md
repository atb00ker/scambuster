# Architecture Decision Records

This directory captures significant technical decisions for the project. Each ADR records **why** a choice was made, not how it is implemented today.

To add a new ADR:

1. Copy `000-template.md` to a new file with the next number in sequence (for example `006-my-decision.md`).
2. Fill in the sections and set the status.
3. Update the status of any ADRs this one supersedes.

## Index

- [001 - Domain-Driven Design and Clean Architecture](./001-domain-driven-design.md)
- [002 - No Accounts, Nothing Stored, No Contact With Reported Sites](./002-no-accounts-and-nothing-stored.md) (replaced by 005)
- [003 - Rust Backend Stack](./003-rust-backend-stack.md)
- [004 - Contracts and Type Sharing](./004-contracts-and-type-sharing.md)
- [005 - Reports Are Kept for the Owner Alone](./005-reports-kept-for-the-owner.md)
