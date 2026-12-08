# Changelog

Notable changes to the Aether ERP plugins, newest first. Dates are commit dates.

## 2026-12-08
- `erp_pos` 0.1.1: a sale paid twice at once is paid once (the second payment's stock issue is taken back, retried until it is), and a sale voided twice at once is voided once.
- `tests/erp_e2e.py`: new sections 12 (ten stock issues and six sales orders at the same moment) and 13 (point of sale). The test owner also needs `party.party_admin`, `currency.currency_admin` and `uom.uom_admin` (tests/README.md).
- `erp_inventory` 0.1.1: posting, voiding and landed costs write stock layers, the counter and the move only if nobody changed them since they were read (retrying, or "try again"), so two issues at once can no longer both take the same stock, and stock documents never share a number. Reservations keep one row per demand. Open layers, the stock report and the dashboards read only layers with stock left, in pages, with no row cap.
- `erp_selling` / `erp_procurement` 0.1.1: document numbers are taken atomically (no two documents share a number, the first number of a year is made once), confirming or sending checks the document is still in the state it was read in, and order-line quantities (delivered, received, invoiced, billed, returned) are only changed from the value they were read at.

## 2026-11-06
- Overview boards and analytics for inventory, manufacturing and POS; line pages and docs.

## 2026-11-05
- Plugin descriptions rewritten in plain language.

## 2026-10-31
- Updated plugin logos, models and pages; new features.

## 2026-10-19
- Standalone support and more inventory features.
- New `erp_pos` plugin, bulk import and export, and opening-stock import.
- New `erp_reports` and `erp_alerts` plugins.

## 2026-10-16
- Inventory: stock counting and landed cost.

## 2026-10-14
- Icons on inventory, item, manufacturing, procurement and selling pages.

## 2026-10-13
- License changed to Business Source License 1.1; ERP SVG asset added.

## 2026-10-12
- Sales order and sales order line models with CRUD operations.

## 2026-07-13
- `.gitignore` excludes `out/`; first README for the ERP workspace.

## 2026-07-08
- Plugin structure refactored: Cargo and plugin files removed, Go modules and Makefiles added for plugin builds, workspace configuration updated.

## 2026-07-07
- README rewritten and a `justfile` added for command automation.
- Initial commit.
