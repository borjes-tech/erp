# ERP end-to-end checks

`erp_e2e.py` drives the ERP plugins over HTTP as two people (the organization owner and a buyer) and checks
that stock, value and documents agree. Plain Python 3, no packages. It is the safety net for changes to money
paths (taxes, numbering, valuation).

## One-time setup (the `projects/test` project)

The open-source edition has one organization, `main`, made by `--init`.

```sh
cd projects/test
A="../../aether/target/debug/aether -c aether.toml"
P=../../plugins/borjestech
$A --load-plugins $P/base $P/crm $P/erp
for p in erp_item erp_pricing erp_inventory erp_procurement erp_manufacturing erp_selling erp_replenishment erp_quality erp_warehouse erp_pos; do
  $A --install-plugin $p --org main
done
for u in erp_owner erp_buyer; do
  $A --create-user --username $u --email $u@test.local --password Test-pass-123 --org main
done
for r in org_admin company.company_owner erp_item.item_admin erp_pricing.pricing_admin erp_inventory.stock_admin \
         erp_procurement.purchase_admin erp_manufacturing.mfg_admin erp_selling.sales_admin \
         erp_replenishment.replenish_admin erp_quality.quality_admin erp_warehouse.wh_admin crm.crm_admin \
         party.party_admin currency.currency_admin uom.uom_admin gl.gl_admin erp_pos.pos_manager; do   # gl.gl_admin: section 10; pos_manager: section 13
  $A --grant-role $r --username erp_owner --org main      # org_admin is held to a plugin's rules like any other role
done
$A --grant-role erp_procurement.purchase_user --username erp_buyer --org main
```

After changing a plugin: `make` in its folder (or `make fast`), `--load-plugins` it again, then
`--upgrade-plugin <name> --org main`.

## Running

```sh
python3 plugins/borjestech/erp/tests/erp_e2e.py --org main          # -v prints every call
```

Stock and documents are kept per company: the script gives both people access to "ERP Test Co" (made when
missing) and works there. It uses fresh items, parties and warehouses every run, so it can be run again and
again. It exits 1 when a check fails. Sections 8 and 9 are skipped when `erp_quality` or `erp_warehouse` is not
installed.

| Section | What it checks |
|---|---|
| 1 | PO → receive → bill; stock and value on hand; over-receipt refused; bill approved |
| 2 | average cost across receipts; issue, void restores exactly; no negative stock |
| 3 | sales order → deliver → invoice; stock value falls at cost; over-invoicing refused |
| 4 | an order unit (a case): conversion, line kept per item unit |
| 5 | scrap needs a reason and reduces stock |
| 6 | MO numbered on confirm, build consumes parts and values finished goods, unbuild returns parts |
| 7 | material request workflow: a buyer cannot approve; ordering needs approval; one PO per supplier |
| 8 | quality gate: receipt refused without an accepted inspection, allowed after |
| 9 | bins, putaway rule, transfer limits, pick list numbered on release, pick takes stock out of the bin |
| 11 | tax groups: two taxes on one price, compound, withholding, included taxes split in proportion, refused combinations, and the totals on a real PO and SO |
| 10 | with `gl_erp` installed: stock value, COGS, revenue, receivable and GRNI in the ledger move by exactly what the documents say, and the trial balance balances |

Section 10 creates the accounts, journals and posting rules it needs from the `gl_erp` templates (install with
`--load-plugins $P/accounting/{gl,gl_payment,gl_erp}` and `--install-plugin gl_erp --org main`).

Not covered yet: the per-tax breakdown in the ledger, landed cost, counts, replenishment.
