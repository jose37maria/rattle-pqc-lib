// Copyright 2026 José Maria Antunes
// SPDX-License-Identifier: GPL-3.0-only
use theirs::FRODO1344_SHAKE as P;

fn random<const L: usize>(tag: &str, i: usize) -> [u8; L] {
    let mut out = [0; L];
    sha3::shake256(format!("{tag} {i}").as_bytes(), &mut out);
    out
}

/// Same keys, ciphertexts and secrets for the same randomness, and the same answer to
/// ciphertexts with a changed bit.
#[test]
fn agrees_with_pqc_rattle() {
    for i in 0..200 {
        let r: [u8; 112] = random("keygen", i);
        let (mut pk, mut sk) = ([0; 21520], [0; 43088]);
        ours::generate(&r, &mut pk, &mut sk);
        let (pk2, sk2) = theirs::keygen(&P, &r).unwrap();
        assert!(pk[..] == pk2[..] && sk[..] == sk2[..], "keys {i}");
        let r: [u8; 96] = random("encaps", i);
        let (mut ct, mut ss) = ([0; 21696], [0; 32]);
        ours::encapsulate(&pk, &r, &mut ct, &mut ss);
        let (ct2, ss2) = theirs::encaps(&P, &pk, &r).unwrap();
        assert!(ct[..] == ct2[..] && ss[..] == ss2[..], "encapsulation {i}");
        let mut back = [0; 32];
        ours::decapsulate(&sk, &ct, &mut back);
        assert_eq!(back, ss);
        let at = u32::from_le_bytes(random("bit", i)) as usize % (8 * ct.len());
        ct[at / 8] ^= 1 << (at % 8);
        ours::decapsulate(&sk, &ct, &mut back);
        assert_eq!(back[..], theirs::decaps(&P, &sk, &ct).unwrap()[..], "damaged {i}");
        assert_ne!(back, ss);
    }
}
