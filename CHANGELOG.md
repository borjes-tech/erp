# Changelog

Notable changes to the Aether ERP plugins, newest first. Dates are commit dates.

## 2026-12-29

- 2026-12-29: `erp_inventory` 0.3.2, `erp_manufacturing` 0.1.3, `erp_pos` 0.1.4, `erp_procurement` 0.1.4, `erp_replenishment` 0.1.3, `erp_selling` 0.2.2: fix: choosing another currency or company on a dashboard did not change the figures. Each is now a list that holds one choice. Workspace 0.5.1.

## 2026-12-25

- 2026-12-25: `erp_item` 0.2.0: record pickers find an item by the beginning of any word of its name, best matches first. Needs Aether 0.6.0. Workspace 0.5.0.

## 2026-12-17

- 2026-12-17: `erp_alerts` 0.1.1, `erp_inventory` 0.3.1, `erp_item` 0.1.2, `erp_manufacturing` 0.1.2, `erp_pos` 0.1.3, `erp_pricing` 0.1.2, `erp_procurement` 0.1.3, `erp_quality` 0.1.2, `erp_replenishment` 0.1.2, `erp_reports` 0.1.1, `erp_selling` 0.2.1, `erp_warehouse` 0.1.2: declare the Aether versions they work with (`aether = ">=0.0.1, <=1.0.0"`).

## 2026-12-14
- `erp_selling` 0.2.0: fix a long delivery timing out after the stock had left, leaving the order undelivered and taking the stock again on retry. It now goes out as delivery notes of up to 8 lines, the rest in the background, and a delivery that stopped half way is finished instead of repeated. An order of more than 100 lines is refused with a message before any stock moves. New permissions: it queues jobs, and runs them as the person who delivered.
- `erp_selling` 0.2.0: fix "Make order" on a long quotation failing and leaving a new order behind on every try. The order's lines are now copied as quoted and saved all at once.
- Workspace 0.4.0.

## 2026-12-14
- `erp_inventory` 0.3.0: fix posting a stock count of more than about a dozen lines failing ("ran out of fuel"). The first 8 lines post at once and the rest in the background. New permissions: it queues jobs, and runs them as the person who posted.
- `erp_inventory` 0.3.0: click a count line to enter its quantity.
- `erp_inventory` 0.3.0: a count sheet now lists everything due (past 25 lines, the rest are added in the background), and "due" is judged warehouse by warehouse.
- Workspace 0.3.0.

## 2026-12-14
- `erp_inventory` 0.2.0: "Count what is due" on Stock counts makes a count sheet for a warehouse: a line for each item and lot not counted within its schedule, ready to fill in. A count line may now have no quantity yet, and posting leaves such lines alone.
- `erp_inventory` 0.2.0: fix inventory analytics and dashboards ignoring everything past the first 1000 rows.
- Workspace 0.2.0.

## 2026-12-13
- Fix: on document pages (orders, invoices, bills, BOMs, price lists, items, inspections, sales) the line tables failed to load and buttons such as Confirm failed, because the page sends the record's key and filters and saves need the full id. `erp_inventory` 0.1.2, `erp_item` 0.1.1, `erp_manufacturing` 0.1.1, `erp_pos` 0.1.2, `erp_pricing` 0.1.1, `erp_procurement` 0.1.2, `erp_quality` 0.1.1, `erp_replenishment` 0.1.1, `erp_selling` 0.1.2, `erp_warehouse` 0.1.1.
- Fix: the warehouse dropdown on the scrap, bin, pick and putaway forms failed to load (`erp_inventory` 0.1.2: `list_warehouses` no longer requires a company).
- Fix: the inventory analytics board failed once there were more than 64 stock moves (`erp_inventory` 0.1.2).
- Fix: confirming many orders at the same moment refused some with "too many documents were numbered" (`erp_selling` 0.1.2, `erp_procurement` 0.1.2).
- `tests/erp_e2e.py`: waits for a new company to be ready, finds it by name, checks the fixes above, and `--keys` runs everything with the ids a page sends. `tests/README.md` lists the roles the script needs.
- Workspace 0.1.1.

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
