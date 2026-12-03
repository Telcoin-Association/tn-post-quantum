//! Wire-size probe: BCS length prefixes and roaring signer bitmaps, using the crate versions
//! pinned by the node's lockfile (bcs 0.1.6, roaring 0.10.12).

use serde::{Serialize, Serializer};

/// A byte string serialized the way the node serializes signatures, digests and bitmaps.
struct ByteStr(Vec<u8>);
impl Serialize for ByteStr {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_bytes(&self.0)
    }
}

#[derive(Serialize)]
struct IntentMessage {
    intent: [u8; 3],
    value: ByteStr,
}

fn bitmap_wire(ids: impl Iterator<Item = u32>) -> (usize, usize) {
    let bm: roaring::RoaringBitmap = ids.collect();
    let mut raw = Vec::new();
    bm.serialize_into(&mut raw).unwrap();
    let wire = bcs::to_bytes(&ByteStr(raw.clone())).unwrap().len();
    (raw.len(), wire)
}

fn main() {
    let msg = bcs::to_bytes(&IntentMessage { intent: [2, 0, 1], value: ByteStr(vec![7; 32]) })
        .unwrap();
    println!("signed vote/certificate message (bcs IntentMessage<Digest>): {} bytes", msg.len());
    for len in [32usize, 48, 96, 666, 897, 1312, 1952, 2420, 3309, 4627, 7856, 17088] {
        let w = bcs::to_bytes(&ByteStr(vec![0; len])).unwrap().len();
        println!("bcs byte string of {len} bytes -> {w} bytes on the wire (+{})", w - len);
    }
    println!();
    println!("| n | q | bitmap raw (signers 0..q) | bitmap on wire | bitmap raw (spread signers) | on wire |");
    for (n, q) in [(10u32, 7u32), (25, 17), (50, 34), (100, 67)] {
        let (r1, w1) = bitmap_wire(0..q);
        // Spread signers: every index except the n - q highest-spaced ones (worst-ish case).
        let step = n as f64 / q as f64;
        let spread = (0..q).map(|i| (i as f64 * step).floor() as u32);
        let (r2, w2) = bitmap_wire(spread);
        println!("| {n} | {q} | {r1} | {w1} | {r2} | {w2} |");
    }
}
