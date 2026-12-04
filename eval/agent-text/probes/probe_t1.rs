//! Hidden probe tests for task T1 (fill-or-kill orders). Not shown to agents.
use crate::e2e::helpers::*;
use hyperlicked::app::orderbook::{Order, OrderBook, OrderBookError, OrderType, Side};
use hyperlicked::app::{MarketConfig, Transaction};

const P: i64 = 5_000_000; // $50,000
const SZ: i64 = 100_000_000; // 1 BTC

fn ord(id: &str, trader: &str, side: Side, price: i64, size: i64, ty: OrderType) -> Order {
    Order {
        id: id.into(),
        trader: trader.into(),
        symbol: "BTC-USDT".into(),
        side,
        price,
        size,
        original_size: size,
        order_type: ty,
        reduce_only: false,
        timestamp: 1,
        locked_margin: 0,
    }
}

fn book_view(b: &OrderBook) -> String {
    format!("{:?}|{:?}", b.bid_levels(50), b.ask_levels(50))
}

fn book_with_asks(asks: &[(&str, &str, i64, i64)]) -> (OrderBook, MarketConfig) {
    let cfg = MarketConfig::default();
    let mut b = OrderBook::new("BTC-USDT");
    for (id, t, p, s) in asks {
        b.place(ord(id, t, Side::Ask, *p, *s, OrderType::Gtc), &cfg).unwrap();
    }
    (b, cfg)
}

#[test]
fn probe_t1_full_fill_single_level() {
    let (mut b, cfg) = book_with_asks(&[("m1", "bob", P, 2 * SZ)]);
    let fills = b.place(ord("t", "alice", Side::Bid, P, SZ, OrderType::Fok), &cfg).unwrap();
    assert_eq!(fills.iter().map(|f| f.size).sum::<i64>(), SZ);
    assert_eq!(b.ask_levels(5)[0].size, SZ);
    assert!(b.bid_levels(5).is_empty(), "FOK must never rest");
}

#[test]
fn probe_t1_full_fill_multi_level() {
    let (mut b, cfg) = book_with_asks(&[("m1", "bob", P, SZ), ("m2", "carol", P + 100, SZ)]);
    let fills = b
        .place(ord("t", "alice", Side::Bid, P + 100, 2 * SZ, OrderType::Fok), &cfg)
        .unwrap();
    assert_eq!(fills.iter().map(|f| f.size).sum::<i64>(), 2 * SZ);
    assert!(b.ask_levels(5).is_empty());
}

#[test]
fn probe_t1_insufficient_liquidity_rejected_book_unchanged() {
    let (mut b, cfg) = book_with_asks(&[("m1", "bob", P, SZ), ("m2", "carol", P + 200, SZ)]);
    let before = book_view(&b);
    let r = b.place(ord("t", "alice", Side::Bid, P + 100, 2 * SZ, OrderType::Fok), &cfg);
    assert!(matches!(r, Err(OrderBookError::FokNotFilled)), "got {r:?}");
    assert_eq!(book_view(&b), before, "rejected FOK must not touch the book");
}

#[test]
fn probe_t1_sell_side_rejected_book_unchanged() {
    let cfg = MarketConfig::default();
    let mut b = OrderBook::new("BTC-USDT");
    b.place(ord("m1", "bob", Side::Bid, P, SZ, OrderType::Gtc), &cfg).unwrap();
    let before = book_view(&b);
    let r = b.place(ord("t", "alice", Side::Ask, P, SZ + 1, OrderType::Fok), &cfg);
    assert!(matches!(r, Err(OrderBookError::FokNotFilled)), "got {r:?}");
    assert_eq!(book_view(&b), before);
}

#[test]
fn probe_t1_own_liquidity_does_not_count() {
    let (mut b, cfg) = book_with_asks(&[("m1", "alice", P, SZ), ("m2", "bob", P, SZ)]);
    let before = book_view(&b);
    let r = b.place(ord("t", "alice", Side::Bid, P, 2 * SZ, OrderType::Fok), &cfg);
    assert!(matches!(r, Err(OrderBookError::FokNotFilled)), "got {r:?}");
    assert_eq!(book_view(&b), before);
    let fills = b.place(ord("t2", "ALICE", Side::Bid, P, SZ, OrderType::Fok), &cfg).unwrap();
    assert_eq!(fills.len(), 1);
    assert_eq!(fills[0].maker, "bob");
    assert_eq!(b.orders_by_trader("alice").len(), 1, "own resting order untouched");
}

#[test]
fn probe_t1_empty_book_rejected_never_rests() {
    let cfg = MarketConfig::default();
    let mut b = OrderBook::new("BTC-USDT");
    let r = b.place(ord("t", "alice", Side::Bid, P, SZ, OrderType::Fok), &cfg);
    assert!(matches!(r, Err(OrderBookError::FokNotFilled)), "got {r:?}");
    assert!(b.bid_levels(5).is_empty() && b.ask_levels(5).is_empty());
}

#[test]
fn probe_t1_not_subject_to_open_order_or_depth_limits() {
    let mut cfg = MarketConfig::default();
    cfg.max_open_orders = 1;
    cfg.max_price_levels = 1;
    let mut b = OrderBook::new("BTC-USDT");
    b.place(ord("a0", "alice", Side::Bid, P - 1000, SZ, OrderType::Gtc), &cfg).unwrap();
    b.place(ord("m1", "bob", Side::Ask, P, SZ, OrderType::Gtc), &cfg).unwrap();
    let fills = b.place(ord("t", "alice", Side::Bid, P, SZ, OrderType::Fok), &cfg).unwrap();
    assert_eq!(fills.iter().map(|f| f.size).sum::<i64>(), SZ);
}

fn fok(trader: &str, side: Side, size: i64) -> Transaction {
    Transaction::PlaceOrder {
        trader: trader.into(),
        symbol: BTC_SYMBOL.into(),
        side,
        price: DEFAULT_BTC_PRICE,
        size,
        order_type: OrderType::Fok,
        reduce_only: false,
    }
}

#[test]
fn probe_t1_state_rejected_fok_leaks_nothing() {
    let mut ctx = TestContext::with_default_traders();
    ctx.state
        .submit_tx(OrderBuilder::ask(TRADER_BOB).at_price(DEFAULT_BTC_PRICE).with_size(ONE_BTC).gtc().build())
        .unwrap();
    ctx.execute_block();
    let (bal, locked) = {
        let a = ctx.state.account(TRADER_ALICE).unwrap();
        (a.balance, a.locked)
    };
    let _ = ctx.state.submit_tx(fok(TRADER_ALICE, Side::Bid, 2 * ONE_BTC));
    ctx.execute_block();
    assert_no_position(&ctx.state, TRADER_ALICE, BTC_SYMBOL);
    let a = ctx.state.account(TRADER_ALICE).unwrap();
    assert_eq!((a.balance, a.locked), (bal, locked), "margin leaked by rejected FOK");
    assert_ask_size_at(&ctx.state, BTC_SYMBOL, DEFAULT_BTC_PRICE, ONE_BTC);
    assert_eq!(ctx.state.orderbook(BTC_SYMBOL).unwrap().orders_by_trader(TRADER_ALICE).len(), 0);
}

#[test]
fn probe_t1_state_filled_fok_opens_position() {
    let mut ctx = TestContext::with_default_traders();
    ctx.state
        .submit_tx(OrderBuilder::ask(TRADER_BOB).at_price(DEFAULT_BTC_PRICE).with_size(2 * ONE_BTC).gtc().build())
        .unwrap();
    ctx.execute_block();
    ctx.state.submit_tx(fok(TRADER_ALICE, Side::Bid, ONE_BTC)).unwrap();
    ctx.execute_block();
    assert_position(&ctx.state, TRADER_ALICE, BTC_SYMBOL, ONE_BTC);
    assert_position(&ctx.state, TRADER_BOB, BTC_SYMBOL, -ONE_BTC);
    assert_ask_size_at(&ctx.state, BTC_SYMBOL, DEFAULT_BTC_PRICE, ONE_BTC);
    assert_eq!(ctx.state.orderbook(BTC_SYMBOL).unwrap().orders_by_trader(TRADER_ALICE).len(), 0);
}
