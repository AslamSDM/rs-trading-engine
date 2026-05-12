use crate::types::{OrderId, Price, Qty, Side};

/// A resting or incoming limit order.
///
/// `qty` is the *remaining* quantity. When the engine partially fills an
/// order, it mutates this field rather than tracking `original - filled`
/// separately. The original quantity, if needed for audit, lives in the
/// `Accepted` event.
///
/// `ts` is a monotonic sequence number assigned by the engine on accept.
/// It is **not** a wall-clock timestamp: we want deterministic tie-break
/// across replays, which clocks cannot give.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order {
    pub id: OrderId,
    pub side: Side,
    pub price: Price,
    pub qty: Qty,
    pub ts: u64,
}

impl Order {
    pub fn new(id: OrderId, side: Side, price: Price, qty: Qty, ts: u64) -> Self {
        Self { id, side, price, qty, ts }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_construct() {
        let o = Order::new(OrderId(1), Side::Bid, Price(10010), Qty(50), 0);
        assert_eq!(o.qty, Qty(50));
        assert_eq!(o.side, Side::Bid);
    }
}
