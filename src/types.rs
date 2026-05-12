#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub struct Price(pub i64);

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub struct Qty(pub u64);

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct OrderId(pub u64);

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Side {
    Bid,
    Ask,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn price_orders_correctly() {
        assert!(Price(100) < Price(200));
        assert_eq!(Price(100), Price(100));
    }

    #[test]
    fn qty_orders_correctly() {
        assert!(Qty(5) < Qty(10));
    }

    #[test]
    fn side_equality() {
        assert_eq!(Side::Bid, Side::Bid);
        assert_ne!(Side::Bid, Side::Ask);
    }
}
