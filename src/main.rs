//! Demo binary. Will grow into a CLI / replay tool later.
//! For now just proves the library links.

use trading_engine::{Price, Qty, Side};

fn main() {
    let p = Price(10010); // $100.10 if tick = $0.01
    let q = Qty(50);
    let s = Side::Bid;
    println!("hello book: side={s:?} price={p:?} qty={q:?}");
}
