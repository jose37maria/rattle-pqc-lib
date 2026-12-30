use aes::cipher::{BlockEncrypt, KeyInit};
use frodokem1344::*;

/// The generator that NIST's known-answer programs use: AES-256-CTR DRBG, no derivation.
struct Drbg { key: [u8; 32], v: [u8; 16] }

impl Drbg {
    fn new(seed: &[u8; 48]) -> Self {
        let mut d = Drbg { key: [0; 32], v: [0; 16] };
        d.update(Some(seed));
        d
    }
    fn block(&mut self) -> [u8; 16] {
        self.v = u128::from_be_bytes(self.v).wrapping_add(1).to_be_bytes();
        let mut b = self.v.into();
        aes::Aes256::new(&self.key.into()).encrypt_block(&mut b);
        b.into()
    }
    fn update(&mut self, data: Option<&[u8; 48]>) {
        let mut t = [0u8; 48];
        for i in 0..3 { t[16 * i..16 * i + 16].copy_from_slice(&self.block()); }
        if let Some(d) = data { for i in 0..48 { t[i] ^= d[i]; } }
        self.key.copy_from_slice(&t[..32]);
        self.v.copy_from_slice(&t[32..]);
    }
    fn fill(&mut self, out: &mut [u8]) {
        for c in out.chunks_mut(16) { let b = self.block(); c.copy_from_slice(&b[..c.len()]); }
        self.update(None);
    }
}

fn hex(s: &str) -> Vec<u8> {
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect()
}

/// The known answer of the scheme's authors, as the pqc-rattle submodule carries it.
#[test]
fn known_answer() {
    let path = "../../gpl/pqc-rattle/vectors/frodo.txt";
    let text = std::fs::read_to_string(path).expect("run: git submodule update --init gpl/pqc-rattle");
    let block = text.split("set = ").find(|b| b.starts_with("frodokem1344shake\n")).unwrap();
    let get = |name: &str| {
        let start = format!("{name} = ");
        hex(block.lines().find_map(|l| l.strip_prefix(start.as_str())).unwrap().trim())
    };
    let mut rng = Drbg::new(&get("seed").try_into().unwrap());
    let mut r = [0; KEYGEN_RANDOM_SIZE];
    rng.fill(&mut r);
    let (mut pk, mut sk) = ([0; PUBLIC_KEY_SIZE], [0; SECRET_KEY_SIZE]);
    generate(&r, &mut pk, &mut sk);
    assert!(pk[..] == get("pk")[..], "public key");
    assert!(sk[..] == get("sk")[..], "secret key");
    let mut r = [0; ENCAPS_RANDOM_SIZE];
    rng.fill(&mut r);
    let (mut ct, mut ss) = ([0; CIPHERTEXT_SIZE], [0; 32]);
    encapsulate(&pk, &r, &mut ct, &mut ss);
    assert!(ct[..] == get("ct")[..], "ciphertext");
    assert_eq!(ss[..], get("ss")[..], "shared secret");
    let mut back = [0; 32];
    decapsulate(&sk, &ct, &mut back);
    assert_eq!(back, ss);
}

#[test]
fn round_trips_and_rejection() {
    let mut rng = Drbg::new(&[7; 48]);
    for round in 0..12 {
        let mut r = [0; KEYGEN_RANDOM_SIZE];
        rng.fill(&mut r);
        let (mut pk, mut sk) = ([0; PUBLIC_KEY_SIZE], [0; SECRET_KEY_SIZE]);
        generate(&r, &mut pk, &mut sk);
        let mut r = [0; ENCAPS_RANDOM_SIZE];
        rng.fill(&mut r);
        let (mut ct, mut ss, mut back) = ([0; CIPHERTEXT_SIZE], [0; 32], [0; 32]);
        encapsulate(&pk, &r, &mut ct, &mut ss);
        decapsulate(&sk, &ct, &mut back);
        assert_eq!(back, ss);
        // One changed bit, in c1, in c2 or in the salt, gives SHAKE256(ct ‖ s).
        let at = [5, 21503, 21504, 21631, 21632, 21695][round % 6];
        ct[at] ^= 1 << (round % 8);
        decapsulate(&sk, &ct, &mut back);
        assert_ne!(back, ss);
        let mut input = ct.to_vec();
        input.extend_from_slice(&sk[..32]);
        let mut rejected = [0; 32];
        sha3::shake256(&input, &mut rejected);
        assert_eq!(back, rejected, "implicit rejection at byte {at}");
    }
}
