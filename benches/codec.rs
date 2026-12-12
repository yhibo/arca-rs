//! Release microbenchmarks run inside the crate to keep authentication and
//! XML internals private. These only exercise checked-in synthetic fixtures.
//! cargo test --release --no-default-features --lib workloads:: -- --ignored --nocapture

use crate::{
    client, http,
    services::wsfev1::{FeCaeSolicitar, FeCaeSolicitarResponse},
    wire::{self, Session, Wire},
};
use std::{hint::black_box, time::Instant};

fn measure<T>(label: &str, mut f: impl FnMut() -> T) {
    const INNER: u32 = 1000;
    let mut trials = [0; 21];
    for _ in 0..100 {
        black_box(f());
    }
    for trial in &mut trials {
        let before = Instant::now();
        for _ in 0..INNER {
            black_box(f());
        }
        *trial = before.elapsed().as_nanos() / u128::from(INNER);
    }
    trials.sort_unstable();
    println!(
        "{label} ns/op median {} p10 {} p90 {}",
        trials[10], trials[2], trials[18]
    );
}

#[test]
#[ignore = "release microbenchmark, offline"]
fn invoice_xml() {
    let (input, output) = include_str!("../tests/fixtures/wsfev1.tsv")
        .lines()
        .find(|s| s.starts_with("<FECAESolicitar "))
        .unwrap()
        .split_once('\t')
        .unwrap();
    let ns = "http://ar.gov.afip.dif.FEV1/";
    let doc = http::document(input).unwrap();
    let req = FeCaeSolicitar::read(doc.root_element(), ns).unwrap();
    let token = "a".repeat(4096);
    let sig = "b".repeat(344);
    let input = || {
        client::encode(
            black_box(&req),
            Some(Session {
                token: &token,
                sign: &sig,
                cuit: "20123456786",
            }),
        )
        .unwrap()
    };
    let xml = format!(
        "<s:Envelope xmlns:s='{}'><s:Body>{output}</s:Body></s:Envelope>",
        http::SOAP
    );
    println!("request {} B, response {} B", input().len(), xml.len());
    measure("encode", input);
    measure("decode", || {
        wire::decode::<FeCaeSolicitarResponse>(black_box(&xml), ns, "FECAESolicitarResponse")
            .unwrap()
    });
}
