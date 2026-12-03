# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Opt-in legacy address normalization with street/house-number formatting, heuristic postal/municipality splitting, optional-field preservation, and redacted debugging.

### Removed

- The account-restricted `informace` operations `dejInfoOJednotce` and `dejNahledLV`, with their `Client::unit_overview`, `Client::ownership_sheet_preview`, `InformationRequest`/`InformationResponse` variants, request/response models, and wire decoding. The official WSDP 3.1 guide (effective 2026-05-04, see `SCHEMAS.md`) documents both functions as available only to statutory free users (“bezúplatní uživatelé”) and verifying persons, so they are outside this ordinary-paying-account client’s supported surface.
- The remaining `dejMBRParcel` parcel bounding-box operation and the whole `informace` service surface: `Client::information`, `Client::parcel_bounding_boxes`, `InformationRequest`/`InformationResponse`, the parcel bounding-box and spatial/GML response models, and `ServiceKind::Information`. Coordinates come from WSDP rather than local computation, but bounding-box functionality is outside this focused library’s use cases. Every report family—including ownership-sheet and unit-information reports—and all searches remain available.

## [0.1.0] - 2026-11-20

### Added

- Initial WSDP 3.1 client foundation, official schema provenance, and public trial configuration.
- Typed code-list, search, information-view, report-version, and explicit password-change APIs with exact identifiers/decimals and raw-preserving codes.
- Independently recoverable report generation, status, bounded waiting, deletion, and explicitly approved raw downloads with inline-base64/MTOM support and charge-uncertainty tracking.
- Complete typed legacy/NTR ownership, property, proceeding, rights, account-statement, price, and bounded monthly-ZIP models with original-byte preservation.
- Fixed-format cadastral-map, collection-document, and geometric-plan PDF workflows with per-output charge approval.
- Official anonymized report fixtures, lifecycle/search/recovery examples, consumer documentation, and stable/MSRV/musl CI checks.
- Full opt-in trial report matrix with late parent/child discovery and separately capped production parcel/building smoke tests.
- Strict XSD lexical/range validation, exact scientific-coordinate conversion, and non-content debugging for credentials, sensitive queries, service messages, and report payloads.
- Typed service-message variants for combined formatted/XML errors 527 and 538, with typed `ServiceError` access and raw-preserving fallback for unknown codes.

[Unreleased]: https://github.com/interaso/wsdp/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/interaso/wsdp/releases/tag/v0.1.0
