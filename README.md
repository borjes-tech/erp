<p align="center">
  <img src="./assets/erp.svg" alt="Aether ERP" width="96">
</p>

<h1 align="center">Aether ERP</h1>

<p align="center">
  <strong>Items, stock, buying, making and selling on a stock ledger that is never edited.</strong><br>
  12 plugins on the Aether platform. Install the whole suite, or only the parts you need.
</p>

---

## Why teams choose it

| | |
|---|---|
| **A stock ledger that stays true** | Quantity and value live in one append-only chain. There are no editable on-hand rows and no stock re-post, so stock can always be explained. |
| **Valuation your way** | Per-company valuation (`fifo`, `average` or `standard`), dated standard cost, lot and serial tracking, and shelf life with first-expired-first-out. |
| **Buy, make and sell on one base** | Procurement, manufacturing and selling all build on inventory and pricing. |
| **Controls built in** | Approval workflows on requests, purchase-order approval limits, credit limits on sales orders, and three-way match on bills. |
| **Books stay separate** | ERP never posts to the ledger. It announces events, and the accounting bridge turns them into entries. |
| **Modular** | Each plugin has its own data, roles and design doc. |

Several companies in one organization: each keeps its own data. See [the multi-company standard](../../docs/MULTI_COMPANY.md).

## What it covers

**Items and pricing**
Categories, SKUs, supplier and customer item codes, per-item unit conversion. Taxes (percent or fixed, inclusive or exclusive), payment terms, and buy and sell price lists with quantity breaks.

**Stock**
Warehouses, moves, cost layers, allocations and reservations. Lots with expiry, physical counts, landed cost, scrap write-offs. Bins in a tree, putaway rules, an append-only bin ledger, pick lists from sales orders and shipments with packages.

**Buying**
Material requests with approval, RFQ compare and award, purchase orders, receipt, bill and three-way match. Supplier returns and debit notes.

**Making**
Multi-level bills of materials, routing and work centres, manufacturing orders with labour absorption and child orders for sub-assemblies. Unbuild of completed orders.

**Selling**
Quotation, sales order, delivery and invoice. Customer returns and credit notes. Optionally create from a CRM deal. Order lines can use a purchase or sales unit, such as a case.

**Planning and quality**
Reorder rules and sales shortfall become draft purchase or manufacturing orders. Quality templates with numeric and pass or fail parameters, inspections with recorded readings, and an `inspection_status` gate.

**Counter, reports and alerts**
Point of sale with sessions, carts, cash or card payment that issues stock in the same step, and a drawer count at close. Sales, purchase, open-order and manufacturing reports with Excel and PDF export. A scheduled morning digest per subscriber, built with that person's own access. Bulk import and export of categories, items and price list rows (dry run first, undoable), and opening stock from a CSV.

## The plugins (12)

| Plugin | What it does | Design |
|---|---|---|
| [`erp_item`](./erp_item) | Categories, SKUs, dated standard cost, per-company valuation | [design](./erp_item/docs/design.md) |
| [`erp_pricing`](./erp_pricing) | Taxes, payment terms, price lists, line calculator | [design](./erp_pricing/docs/design.md) |
| [`erp_inventory`](./erp_inventory) | Warehouses and the stock ledger, lots, counts, landed cost | [design](./erp_inventory/docs/design.md) |
| [`erp_procurement`](./erp_procurement) | RFQ, PO, receive, bill, match, returns, debit notes | [design](./erp_procurement/docs/design.md) |
| [`erp_manufacturing`](./erp_manufacturing) | BOM, routing, work centres, manufacturing orders | [design](./erp_manufacturing/docs/design.md) |
| [`erp_selling`](./erp_selling) | Quotation, sales order, deliver, invoice, returns, credit notes | [design](./erp_selling/docs/design.md) |
| [`erp_replenishment`](./erp_replenishment) | Reorder rules and shortfall to draft PO or MO | [design](./erp_replenishment/docs/design.md) |
| [`erp_warehouse`](./erp_warehouse) | Bins, putaway rules, pick lists and shipments | [design](./erp_warehouse/docs/design.md) |
| [`erp_quality`](./erp_quality) | Inspection templates, inspections and readings | [design](./erp_quality/docs/design.md) |
| [`erp_reports`](./erp_reports) | Read-only sales, purchase, order and manufacturing reports | [design](./erp_reports/docs/design.md) |
| [`erp_alerts`](./erp_alerts) | Daily digest: expiring lots, late orders, overdue bills, open requests | [design](./erp_alerts/docs/design.md) |
| [`erp_pos`](./erp_pos) | Cashier sessions, carts, payment that issues stock, drawer count | [design](./erp_pos/docs/design.md) |

## Works with the other workspaces

| Workspace | How it fits |
|---|---|
| [**base**](../base) | `company`, `uom`, `currency` and `party` give the legal entity, units, money, suppliers and customers |
| [**accounting**](../accounting) | The general ledger stays in `gl`. [`gl_erp`](../accounting/gl_erp) turns stock, bill and invoice events into entries |
| [**crm**](../crm) | Pipeline and customers live in CRM. `erp_selling` can open a sales order from a deal |

ERP does not post the books. Inventory emits `stock_posted`, `stock_voided` and `stock_revalued`. Procurement emits `purchase_bill_approved` and `purchase_debit_note_approved`. Selling emits `sales_invoice_approved` and `sales_credit_note_approved`. Manufacturing emits `mo_completed`. Install `gl_erp` when you use accounting and ERP together.

## Not covered

Barcode scanning, sampling plans and corrective actions, carrier rates and labels, wave picking, subcontracting, blanket orders, product variants and kits, multi-tax and withholding, finite-capacity scheduling, partial completion of one manufacturing order, forecast-driven planning, transactions between companies (each company keeps its own stock, documents and numbering; the item catalogue, price lists and taxes are shared by the organization).

## Getting started

```text
base: currency → country → party → company → uom
erp_item → erp_pricing
erp_item → erp_inventory
erp_inventory + erp_pricing → erp_procurement | erp_manufacturing
erp_inventory + erp_pricing + crm_customer + crm_deal → erp_selling
erp_procurement + erp_manufacturing + erp_selling → erp_replenishment
erp_item → erp_quality
erp_inventory + erp_item → erp_warehouse   # erp_selling optional

# optional GL bridge (accounting workspace)
gl → gl_erp   # after erp_inventory, erp_procurement, erp_selling, erp_manufacturing
```

Run `--sync-models` on each plugin after its dependencies are in the catalog, then `--load-plugin` (or `--install-plugin` or `--watch`). The members of the workspace are declared in [`workspace.toml`](./workspace.toml).

## Documentation

- **Design:** each plugin keeps its design next to its code, in `<plugin>/docs/design.md`.
- **Changes:** see [`CHANGELOG.md`](./CHANGELOG.md).

## Status

Version 0.1.0. Licensed under the Apache License 2.0, see [`LICENSE`](./LICENSE).
