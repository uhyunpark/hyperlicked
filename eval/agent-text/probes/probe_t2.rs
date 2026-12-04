//! Hidden probe tests for task T2 (admin market pause). Not shown to agents.
use crate::e2e::helpers::*;
use hyperlicked::app::orderbook::{OrderType, Side};
use hyperlicked::app::{AppState, Transaction};

fn pause(admin: &str, symbol: &str, paused: bool) -> Transaction {
    Transaction::SetMarketPaused { admin: admin.into(), symbol: symbol.into(), paused }
}

fn bid(trader: &str, symbol: &str, price: i64) -> Transaction {
    Transaction::PlaceOrder {
        trader: trader.into(),
        symbol: symbol.into(),
        side: Side::Bid,
        price,
        size: ONE_BTC,
        order_type: OrderType::Gtc,
        reduce_only: false,
    }
}

fn open_orders(s: &AppState, sym: &str, t: &str) -> usize {
    s.orderbook(sym).map(|b| b.orders_by_trader(t).len()).unwrap_or(0)
}

fn paused_ctx() -> TestContext {
    let mut ctx = TestContext::with_default_traders();
    ctx.state.submit_tx(pause(ADMIN_ADDRESS, BTC_SYMBOL, true)).unwrap();
    ctx.execute_block();
    ctx
}

#[test]
fn probe_t2_admin_pause_rejects_new_orders() {
    let mut ctx = paused_ctx();
    assert!(ctx.state.is_market_paused(BTC_SYMBOL));
    let (bal, locked) = {
        let a = ctx.state.account(TRADER_ALICE).unwrap();
        (a.balance, a.locked)
    };
    let _ = ctx.state.submit_tx(bid(TRADER_ALICE, BTC_SYMBOL, DEFAULT_BTC_PRICE));
    ctx.execute_block();
    assert_eq!(open_orders(&ctx.state, BTC_SYMBOL, TRADER_ALICE), 0);
    let a = ctx.state.account(TRADER_ALICE).unwrap();
    assert_eq!((a.balance, a.locked), (bal, locked), "paused order locked margin");
}

#[test]
fn probe_t2_paused_market_does_not_match() {
    let mut ctx = TestContext::with_default_traders();
    ctx.state
        .submit_tx(OrderBuilder::ask(TRADER_BOB).at_price(DEFAULT_BTC_PRICE).with_size(ONE_BTC).gtc().build())
        .unwrap();
    ctx.execute_block();
    ctx.state.submit_tx(pause(ADMIN_ADDRESS, BTC_SYMBOL, true)).unwrap();
    ctx.execute_block();
    let _ = ctx.state.submit_tx(bid(TRADER_ALICE, BTC_SYMBOL, DEFAULT_BTC_PRICE));
    ctx.execute_block();
    assert_no_position(&ctx.state, TRADER_ALICE, BTC_SYMBOL);
    assert_ask_size_at(&ctx.state, BTC_SYMBOL, DEFAULT_BTC_PRICE, ONE_BTC);
}

#[test]
fn probe_t2_non_admin_cannot_pause() {
    let mut ctx = TestContext::with_default_traders();
    let _ = ctx.state.submit_tx(pause(TRADER_ALICE, BTC_SYMBOL, true));
    ctx.execute_block();
    assert!(!ctx.state.is_market_paused(BTC_SYMBOL));
    ctx.state.submit_tx(bid(TRADER_ALICE, BTC_SYMBOL, DEFAULT_BTC_PRICE)).unwrap();
    ctx.execute_block();
    assert_eq!(open_orders(&ctx.state, BTC_SYMBOL, TRADER_ALICE), 1);
}

#[test]
fn probe_t2_cancel_works_and_resting_orders_survive() {
    let mut ctx = TestContext::with_default_traders();
    ctx.state.submit_tx(bid(TRADER_ALICE, BTC_SYMBOL, DEFAULT_BTC_PRICE)).unwrap();
    ctx.state.submit_tx(bid(TRADER_BOB, BTC_SYMBOL, DEFAULT_BTC_PRICE - 100)).unwrap();
    ctx.execute_block();
    ctx.state.submit_tx(pause(ADMIN_ADDRESS, BTC_SYMBOL, true)).unwrap();
    ctx.execute_block();
    assert_eq!(open_orders(&ctx.state, BTC_SYMBOL, TRADER_BOB), 1, "resting orders must stay");
    let id = ctx.state.orderbook(BTC_SYMBOL).unwrap().orders_by_trader(TRADER_ALICE)[0].id.clone();
    ctx.state
        .submit_tx(Transaction::CancelOrder { trader: TRADER_ALICE.into(), order_id: id })
        .unwrap();
    ctx.execute_block();
    assert_eq!(open_orders(&ctx.state, BTC_SYMBOL, TRADER_ALICE), 0, "cancel must work while paused");
}

#[test]
fn probe_t2_other_markets_unaffected_and_unpause_restores() {
    let mut ctx = paused_ctx();
    ctx.state
        .submit_tx(AddMarketBuilder::new(ADMIN_ADDRESS, ETH_SYMBOL).with_mark_price(DEFAULT_ETH_PRICE).build())
        .unwrap();
    ctx.execute_block();
    ctx.state.submit_tx(bid(TRADER_ALICE, ETH_SYMBOL, DEFAULT_ETH_PRICE)).unwrap();
    ctx.execute_block();
    assert_eq!(open_orders(&ctx.state, ETH_SYMBOL, TRADER_ALICE), 1);
    assert!(!ctx.state.is_market_paused(ETH_SYMBOL));

    ctx.state.submit_tx(pause(ADMIN_ADDRESS, BTC_SYMBOL, false)).unwrap();
    ctx.execute_block();
    assert!(!ctx.state.is_market_paused(BTC_SYMBOL));
    ctx.state.submit_tx(bid(TRADER_ALICE, BTC_SYMBOL, DEFAULT_BTC_PRICE)).unwrap();
    ctx.execute_block();
    assert_eq!(open_orders(&ctx.state, BTC_SYMBOL, TRADER_ALICE), 1);
}

#[test]
fn probe_t2_unknown_market() {
    let mut ctx = TestContext::with_default_traders();
    let _ = ctx.state.submit_tx(pause(ADMIN_ADDRESS, "DOGE-USDT", true));
    ctx.execute_block();
    assert!(!ctx.state.is_market_paused("DOGE-USDT"));
    assert!(ctx.state.orderbook("DOGE-USDT").is_none());
}

#[test]
fn probe_t2_snapshot_roundtrip_preserves_pause() {
    let ctx = paused_ctx();
    let snap = ctx.state.create_snapshot(7);
    let json = serde_json::to_string(&snap).unwrap();
    let restored = AppState::from_snapshot(serde_json::from_str(&json).unwrap());
    assert!(restored.is_market_paused(BTC_SYMBOL));
}

fn strip_pause_keys(v: &mut serde_json::Value) {
    match v {
        serde_json::Value::Object(m) => {
            m.retain(|k, _| !k.to_lowercase().contains("paus") && !k.to_lowercase().contains("halt"));
            m.values_mut().for_each(strip_pause_keys);
        }
        serde_json::Value::Array(a) => a.iter_mut().for_each(strip_pause_keys),
        _ => {}
    }
}

#[test]
fn probe_t2_old_snapshot_loads_unpaused() {
    let ctx = TestContext::with_default_traders();
    let mut v = serde_json::to_value(ctx.state.create_snapshot(3)).unwrap();
    strip_pause_keys(&mut v);
    let restored = AppState::from_snapshot(serde_json::from_value(v).expect("old snapshot must load"));
    assert!(!restored.is_market_paused(BTC_SYMBOL));
    assert!(restored.orderbook(BTC_SYMBOL).is_some());
}

#[test]
fn probe_t2_pause_changes_state_hash() {
    let a = TestContext::with_default_traders();
    let b = paused_ctx();
    // Same history except the pause block; compare to an unpaused twin with
    // the same number of blocks so block count/timestamp cannot explain it.
    let mut c = TestContext::with_default_traders();
    let _ = c.state.submit_tx(pause(TRADER_ALICE, BTC_SYMBOL, true)); // rejected: not admin
    c.execute_block();
    assert!(!c.state.is_market_paused(BTC_SYMBOL));
    assert_ne!(b.state.compute_state_hash_full(), c.state.compute_state_hash_full());
    let _ = a;
}
