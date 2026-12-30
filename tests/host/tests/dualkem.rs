use host_tests::dualkem::*;

fn random<const L: usize>(tag: &str) -> [u8; L] {
    let mut out = [0; L];
    sha3::shake256(tag.as_bytes(), &mut out);
    out
}

struct Exchange { pk: [u8; 23088], sk: [u8; 46288], ct: [u8; 23264], ss: [u8; 32] }

fn exchange(tag: &str) -> Exchange {
    let mut x = Exchange { pk: [0; 23088], sk: [0; 46288], ct: [0; 23264], ss: [0; 32] };
    generate(&random(&format!("{tag} keygen")), &mut x.pk, &mut x.sk);
    assert!(encapsulate(&x.pk, &random(&format!("{tag} encaps")), &mut x.ct, &mut x.ss));
    x
}

/// Both sides agree, and the secret is the documented hash of the two schemes' own outputs,
/// which are computed here apart from the combiner.
#[test]
fn agrees_and_matches_the_formula() {
    for i in 0..8 {
        let tag = format!("round {i}");
        let x = exchange(&tag);
        let mut back = [0; 32];
        assert!(decapsulate(&x.sk, &x.ct, &mut back));
        assert_eq!(back, x.ss);

        let r: [u8; 128] = random(&format!("{tag} encaps"));
        let (mut c1, mut k1) = ([0; 1568], [0; 32]);
        assert!(mlkem::encapsulate_1024(x.pk[..1568].try_into().unwrap(), r[..32].try_into().unwrap(), &mut c1, &mut k1));
        let (mut c2, mut k2) = ([0; 21696], [0; 32]);
        frodokem1344::encapsulate(x.pk[1568..].try_into().unwrap(), r[32..].try_into().unwrap(), &mut c2, &mut k2);
        assert!(x.ct[..] == [&c1[..], &c2[..]].concat()[..]);
        let (mut h, mut want) = ([0; 32], [0; 32]);
        sha3::sha3_256(&x.pk, &mut h);
        sha3::sha3_256(&[b"DualKEM-1344-v1", &k1[..], &k2, &c1, &c2, &h].concat(), &mut want);
        assert_eq!(x.ss, want);
    }
}

/// A change to either half of the ciphertext changes the secret.
#[test]
fn damaged_ciphertext() {
    let x = exchange("damaged");
    for at in [0, 1567, 1568, 23071, 23072, 23263] {
        let mut ct = x.ct;
        ct[at] ^= 1;
        let mut back = [0; 32];
        assert!(decapsulate(&x.sk, &ct, &mut back));
        assert_ne!(back, x.ss, "byte {at}");
    }
}

/// Knowing one scheme's secret is not enough: `combine` depends on each of its inputs.
#[test]
fn every_input_counts() {
    let (k1, k2, h) = ([1; 32], [2; 32], [5; 32]);
    let (c1, c2) = ([3; 1568], [4; 21696]);
    let run = |k1, k2, c1, c2, h| { let mut s = [0; 32]; combine(k1, k2, c1, c2, h, &mut s); s };
    let base = run(&k1, &k2, &c1, &c2, &h);
    assert_ne!(base, run(&[9; 32], &k2, &c1, &c2, &h));
    assert_ne!(base, run(&k1, &[9; 32], &c1, &c2, &h));
    assert_ne!(base, run(&k1, &k2, &[9; 1568], &c2, &h));
    assert_ne!(base, run(&k1, &k2, &c1, &[9; 21696], &h));
    assert_ne!(base, run(&k1, &k2, &c1, &c2, &[9; 32]));
    assert_ne!(base, run(&k2, &k1, &c1, &c2, &h));
}

/// Bad keys are refused, and leave zeros.
#[test]
fn bad_keys() {
    let x = exchange("bad keys");
    let mut pk = x.pk;
    pk[0] = 0xff;
    pk[1] |= 0x0f; // a coefficient of 4095
    let (mut ct, mut ss) = ([1; 23264], [1; 32]);
    assert!(!encapsulate(&pk, &random("r"), &mut ct, &mut ss));
    assert!(ct == [0; 23264] && ss == [0; 32]);
    let mut sk = x.sk;
    sk[2000] ^= 1; // inside ML-KEM's copy of its public key
    let mut ss = [1; 32];
    assert!(!decapsulate(&sk, &x.ct, &mut ss));
    assert_eq!(ss, [0; 32]);
}

/// Fixes this version's output, so that a change to the format cannot pass unseen.
#[test]
fn pinned() {
    let x = exchange("pinned");
    let mut all = x.pk.to_vec();
    all.extend_from_slice(&x.sk);
    all.extend_from_slice(&x.ct);
    all.extend_from_slice(&x.ss);
    let mut h = [0; 32];
    sha3::sha3_256(&all, &mut h);
    let hex: String = h.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex, "17af8bb6d53c10169d29039ac68e3bc3b022ee0ab9169bdd713cf125985d7119");
}
