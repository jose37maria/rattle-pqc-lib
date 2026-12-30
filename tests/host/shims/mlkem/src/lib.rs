//! The part of rattle-mlkem's interface that this library uses, over RustCrypto's ml-kem.
//! It makes the two checks of FIPS 203 (§7.2 and §7.3) itself, as rattle-mlkem's functions do.
use ml_kem::kem::Decapsulate;
use ml_kem::{Encoded, EncodedSizeUser, EncapsulateDeterministic, KemCore, MlKem1024, B32};

type Dk = <MlKem1024 as KemCore>::DecapsulationKey;
type Ek = <MlKem1024 as KemCore>::EncapsulationKey;

/// Whether every 12-bit coefficient is below q.
fn reduced(bytes: &[u8]) -> bool {
    bytes.chunks_exact(3).all(|b| {
        let x = b[0] as u16 | (b[1] as u16 & 15) << 8;
        let y = (b[1] >> 4) as u16 | (b[2] as u16) << 4;
        x < 3329 && y < 3329
    })
}

pub fn generate_1024(seed: &[u8; 64], ek: &mut [u8; 1568], dk: &mut [u8; 3168]) {
    let d = B32::try_from(&seed[..32]).unwrap();
    let z = B32::try_from(&seed[32..]).unwrap();
    let (d_key, e_key) = MlKem1024::generate_deterministic(&d, &z);
    ek.copy_from_slice(&e_key.as_bytes());
    dk.copy_from_slice(&d_key.as_bytes());
}

pub fn encapsulate_1024(ek: &[u8; 1568], m: &[u8; 32], ct: &mut [u8; 1568], secret: &mut [u8; 32]) -> bool {
    if !reduced(&ek[..1536]) {
        return false;
    }
    let key = Ek::from_bytes(&Encoded::<Ek>::try_from(&ek[..]).unwrap());
    let (c, k) = key.encapsulate_deterministic(&B32::try_from(&m[..]).unwrap()).unwrap();
    ct.copy_from_slice(&c);
    secret.copy_from_slice(&k);
    true
}

pub fn decapsulate_1024(dk: &[u8; 3168], ct: &[u8; 1568], secret: &mut [u8; 32]) -> bool {
    let mut h = [0u8; 32];
    sha3::sha3_256(&dk[1536..3104], &mut h);
    if h[..] != dk[3104..3136] || !reduced(&dk[..1536]) || !reduced(&dk[1536..3072]) {
        return false;
    }
    let key = Dk::from_bytes(&Encoded::<Dk>::try_from(&dk[..]).unwrap());
    let k = key.decapsulate(&ml_kem::Ciphertext::<MlKem1024>::try_from(&ct[..]).unwrap()).unwrap();
    secret.copy_from_slice(&k);
    true
}
