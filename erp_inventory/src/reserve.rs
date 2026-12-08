//! Stock reservations: one row per demand (an order line, a manufacturing order) holding what is still reserved
//! for it. Reserving and releasing change that row in place, so the rows of an item stay as many as the demands
//! open on it. Rows written before this were one per reserve or release; the first change to a demand folds
//! its old rows into one.

use aether_sdk::decimal::Decimal;
use aether_sdk::prelude::*;

use crate::common::{id_of, qty_of, require, require_reader, require_user, text, Record};
use crate::moves::open_layers;
use crate::rules::{on_hand as on_hand_of, Layer, QTY_SCALE};

#[derive(Deserialize)]
struct ReserveInput {
    company: String,
    item: String,
    warehouse: String,
    qty: Decimal,
    demand_kind: String,
    demand_id: String,
    #[serde(default)]
    lot: Option<String>,
}

#[derive(Deserialize)]
struct ReservedQuery {
    company: String,
    item: String,
    warehouse: String,
    #[serde(default)]
    lot: Option<String>,
    /// With both, the answer also says how much of the hold belongs to that demand.
    #[serde(default)]
    demand_kind: Option<String>,
    #[serde(default)]
    demand_id: Option<String>,
}

/// Reservations of an item in a warehouse that still hold something (released demands keep a row at zero).
fn live_rows(company: &str, item: &str, warehouse: &str, lot: Option<&str>) -> Result<Vec<Record>> {
    let mut rows: Vec<Record> = db::find("stock_reservation")
        .matching(
            aether_sdk::db::Filter::eq("company", company)
                .and(aether_sdk::db::Filter::eq("item", item))
                .and(aether_sdk::db::Filter::eq("warehouse", warehouse))
                .and(aether_sdk::db::Filter::ne("qty", 0)),
        )
        .limit(5000)
        .all()?;
    if rows.len() >= 5000 {
        return Err(Error::msg("more than 5000 open reservations for this item and warehouse"));
    }
    keep_lot(&mut rows, lot);
    Ok(rows)
}

fn keep_lot(rows: &mut Vec<Record>, lot: Option<&str>) {
    match lot {
        Some(lot) => rows.retain(|r| text(r, "lot") == Some(lot)),
        None => rows.retain(|r| text(r, "lot").unwrap_or("").is_empty()),
    }
}

fn sum(rows: &[Record]) -> Result<Decimal> {
    rows.iter().try_fold(Decimal::zero(QTY_SCALE), |acc, r| acc.checked_add(qty_of(r, "qty")?))
}

pub(crate) fn reserved_qty(company: &str, item: &str, warehouse: &str, lot: Option<&str>) -> Result<Decimal> {
    sum(&live_rows(company, item, warehouse, lot)?)
}

/// The rows of one demand (one, once it has been folded).
fn demand_rows(company: &str, item: &str, warehouse: &str, lot: Option<&str>, demand_kind: &str, demand_id: &str) -> Result<Vec<Record>> {
    let mut rows: Vec<Record> = db::find("stock_reservation")
        .filter("company", company)
        .filter("item", item)
        .filter("warehouse", warehouse)
        .filter("demand_kind", demand_kind)
        .filter("demand_id", demand_id)
        .order_by("seq")
        .limit(5000)
        .all()?;
    keep_lot(&mut rows, lot);
    Ok(rows)
}

/// Net qty reserved for one demand.
pub(crate) fn reserved_for_demand(
    company: &str,
    item: &str,
    warehouse: &str,
    lot: Option<&str>,
    demand_kind: &str,
    demand_id: &str,
) -> Result<Decimal> {
    let net = sum(&demand_rows(company, item, warehouse, lot, demand_kind, demand_id)?)?;
    Ok(if net.is_negative() { Decimal::zero(QTY_SCALE) } else { net })
}

struct Target {
    company: String,
    item: String,
    warehouse: String,
    lot: Option<String>,
    demand_kind: String,
    demand_id: String,
}

fn target(input: &ReserveInput) -> Result<Target> {
    if input.demand_kind.trim().is_empty() || input.demand_id.trim().is_empty() {
        return Err(Error::msg("name the demand (kind and id)"));
    }
    let company = require("company.company", &input.company, "company")?;
    let item: Record = plugins::call("erp_item", "get_item", &json!({ "id": input.item }))?;
    let warehouse = require("stock_warehouse", &input.warehouse, "warehouse")?;
    Ok(Target {
        company: id_of(&company)?.to_string(),
        item: id_of(&item)?.to_string(),
        warehouse: id_of(&warehouse)?.to_string(),
        lot: input.lot.clone().filter(|s| !s.is_empty()),
        demand_kind: input.demand_kind.trim().to_string(),
        demand_id: input.demand_id.trim().to_string(),
    })
}

/// Set the demand's reservation to `net`: its one row is changed (guarded by what it held, so two changes at
/// once cannot lose one), older rows of the demand are folded into it, and a demand with no row gets one.
fn set_demand(t: &Target, rows: &[Record], net: Decimal) -> Result<Record> {
    match rows.split_first() {
        Some((keep, rest)) => {
            let mut tx = db::transaction().update_if(
                "stock_reservation",
                id_of(keep)?,
                &json!({ "qty": net }),
                &json!({ "qty": qty_of(keep, "qty")? }),
            );
            for old in rest {
                tx = tx.delete("stock_reservation", id_of(old)?);
            }
            tx.run().map_err(|e| match e.or("could not change the reservation") {
                e if db::is_changed_since_read(&e) => Error::msg("the reservation changed at the same moment; try again"),
                e => e,
            })?;
            require("stock_reservation", id_of(keep)?, "reservation")
        }
        None => {
            let mut data = json!({
                "company": t.company,
                "item": t.item,
                "warehouse": t.warehouse,
                "qty": net,
                "demand_kind": t.demand_kind,
                "demand_id": t.demand_id,
                "seq": 1,
            });
            if let Some(lot) = &t.lot {
                data["lot"] = json!(lot);
            }
            db::create("stock_reservation", &data).map_err(|e| e.or("could not reserve"))
        }
    }
}

fn do_reserve(input: ReserveInput) -> Result<Record> {
    require_user()?;
    let qty = input.qty.with_scale(QTY_SCALE)?;
    if qty.is_zero() || qty.is_negative() {
        return Err(Error::msg("reserve quantity must be greater than zero"));
    }
    let t = target(&input)?;
    let open = open_layers(&t.company, &t.item, &t.warehouse, t.lot.as_deref())?;
    let layers: Vec<Layer> = open.into_iter().map(|(_, l)| l).collect();
    let (on_hand, _) = on_hand_of(&layers)?;
    let reserved = reserved_qty(&t.company, &t.item, &t.warehouse, t.lot.as_deref())?;
    let available = on_hand.checked_sub(reserved)?;
    if qty > available {
        return Err(Error::msg(format!("not enough available stock: need {qty}, available {available}")));
    }
    let rows = demand_rows(&t.company, &t.item, &t.warehouse, t.lot.as_deref(), &t.demand_kind, &t.demand_id)?;
    let net = sum(&rows)?.checked_add(qty)?;
    set_demand(&t, &rows, net)
}

fn do_release(input: ReserveInput) -> Result<Record> {
    require_user()?;
    let qty = input.qty.with_scale(QTY_SCALE)?;
    if qty.is_zero() || qty.is_negative() {
        return Err(Error::msg("release quantity must be greater than zero"));
    }
    let t = target(&input)?;
    let rows = demand_rows(&t.company, &t.item, &t.warehouse, t.lot.as_deref(), &t.demand_kind, &t.demand_id)?;
    let open = sum(&rows)?;
    if qty > open {
        return Err(Error::msg(format!("cannot release {qty}: only {open} reserved for this demand")));
    }
    set_demand(&t, &rows, open.checked_sub(qty)?)
}

fn do_reserved(input: ReservedQuery) -> Result<Value> {
    require_reader()?;
    let company = require("company.company", &input.company, "company")?;
    let item: Record = plugins::call("erp_item", "get_item", &json!({ "id": input.item }))?;
    let warehouse = require("stock_warehouse", &input.warehouse, "warehouse")?;
    let qty = reserved_qty(
        id_of(&company)?,
        id_of(&item)?,
        id_of(&warehouse)?,
        input.lot.as_deref().filter(|s| !s.is_empty()),
    )?;
    let mut out = json!({
        "item": id_of(&item)?,
        "warehouse": id_of(&warehouse)?,
        "reserved": qty,
    });
    if let (Some(kind), Some(id)) = (input.demand_kind.as_deref(), input.demand_id.as_deref()) {
        out["for_demand"] = json!(reserved_for_demand(
            id_of(&company)?,
            id_of(&item)?,
            id_of(&warehouse)?,
            input.lot.as_deref().filter(|s| !s.is_empty()),
            kind,
            id,
        )?);
    }
    Ok(out)
}

handler! {
    fn reserve(input: ReserveInput) -> Record { do_reserve(input) }
    fn release(input: ReserveInput) -> Record { do_release(input) }
    fn reserved(input: ReservedQuery) -> Value { do_reserved(input) }
}
