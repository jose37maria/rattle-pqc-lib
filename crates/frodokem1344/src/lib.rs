// Copyright 2026 José Maria Antunes
// SPDX-License-Identifier: Apache-2.0
//
// FrodoKEM-1344-SHAKE, the salted scheme (the one of the ISO text, not eFrodoKEM).
//
// FrodoKEM rests on plain learning with errors. Unlike ML-KEM it uses no ring or module, so
// an attack on that structure would not reach it. The price is size: a public key and a
// ciphertext take about 21 KB each.
//
// Written for this library from the FrodoKEM specification, whose names it keeps: S, E, B
// and V are its matrices. The caller supplies the randomness, fresh for each call.
//
// Plain loops and fixed-size arrays only, so that the file builds both with Rattle and with
// stable Rust, which is how tests/host tests it. No branch and no index depends on a secret
// in this source. Nothing shows that the compiled code keeps that property. Secrets on the
// stack are not wiped.

/// The dimension of the lattice problem.
pub const N: usize = 1344;
/// The secrets have this many rows, and the message matrix is this wide and tall.
pub const NBAR: usize = 8;

pub const PUBLIC_KEY_SIZE: usize = 21520;
pub const SECRET_KEY_SIZE: usize = 43088;
pub const CIPHERTEXT_SIZE: usize = 21696;
pub const SHARED_SECRET_SIZE: usize = 32;
/// s, seedSE and z: 32, 64 and 16 bytes.
pub const KEYGEN_RANDOM_SIZE: usize = 112;
/// The message u and the salt: 32 and 64 bytes.
pub const ENCAPS_RANDOM_SIZE: usize = 96;

const NARROW: usize = 10752; // N * NBAR, the entries of S, E and B
const NARROW_BYTES: usize = 21504; // two bytes for each
const SEED_A: usize = 16;
const ROW_BYTES: usize = 2688; // one row of A

// The cumulative distribution of the error, as the specification's table for 1344.
const CDF: [u16; 7] = [9142, 23462, 30338, 32361, 32725, 32765, 32767];

/// Turns 16 random bits into an error between -6 and 6, modulo 2^16. It reads the whole
/// table whatever the bits are.
fn sample(random: u16) -> u16 {
    let t = random >> 1;
    let mut e = 0u16;
    let mut i = 0;
    while i < 6 {
        // 1 if CDF[i] < t. Both are below 2^15, so the difference borrows exactly then.
        e = e.wrapping_add(CDF[i].wrapping_sub(t) >> 15);
        i += 1;
    }
    let sign = 0u16.wrapping_sub(random & 1);
    (e ^ sign).wrapping_sub(sign)
}

/// Row `i` of the public matrix A, from its seed.
fn row_of_a(seed_a: &[u8; SEED_A], i: usize, row: &mut [u16; N]) {
    let mut input = [0u8; 18];
    input[0] = (i & 0xff) as u8;
    input[1] = ((i >> 8) & 0xff) as u8;
    let mut j = 0;
    while j < SEED_A {
        input[2 + j] = seed_a[j];
        j += 1;
    }
    let mut bytes = [0u8; ROW_BYTES];
    sha3::shake128(&input, &mut bytes);
    let mut j = 0;
    while j < N {
        row[j] = (bytes[2 * j] as u16) | ((bytes[2 * j + 1] as u16) << 8);
        j += 1;
    }
}

/// Fills `out` with errors from the random bytes that start at `from`.
fn sample_narrow(random: &[u8], from: usize, out: &mut [u16; NARROW]) {
    let mut i = 0;
    while i < NARROW {
        let at = from + 2 * i;
        out[i] = sample((random[at] as u16) | ((random[at + 1] as u16) << 8));
        i += 1;
    }
}

/// B = A S + E. `st` is S transposed, a row for each of the NBAR secrets.
fn a_times_s(seed_a: &[u8; SEED_A], st: &[u16; NARROW], e: &[u16; NARROW], b: &mut [u16; NARROW]) {
    let mut row = [0u16; N];
    let mut i = 0;
    while i < N {
        row_of_a(seed_a, i, &mut row);
        let mut k = 0;
        while k < NBAR {
            let mut sum = e[i * NBAR + k];
            let mut j = 0;
            while j < N {
                sum = sum.wrapping_add(row[j].wrapping_mul(st[k * N + j]));
                j += 1;
            }
            b[i * NBAR + k] = sum;
            k += 1;
        }
        i += 1;
    }
}

/// B' = S' A + E'.
fn s_times_a(seed_a: &[u8; SEED_A], sp: &[u16; NARROW], ep: &[u16; NARROW], bp: &mut [u16; NARROW]) {
    let mut i = 0;
    while i < NARROW {
        bp[i] = ep[i];
        i += 1;
    }
    let mut row = [0u16; N];
    let mut i = 0;
    while i < N {
        row_of_a(seed_a, i, &mut row);
        let mut k = 0;
        while k < NBAR {
            let s = sp[k * N + i];
            let mut j = 0;
            while j < N {
                bp[k * N + j] = bp[k * N + j].wrapping_add(s.wrapping_mul(row[j]));
                j += 1;
            }
            k += 1;
        }
        i += 1;
    }
}

/// The two bytes of `value` at `out[at]`, the high one first, as Pack writes 16-bit entries.
fn pack(value: u16, out: &mut [u8], at: usize) {
    out[at] = (value >> 8) as u8;
    out[at + 1] = (value & 0xff) as u8;
}

fn unpack(bytes: &[u8], at: usize) -> u16 {
    ((bytes[at] as u16) << 8) | (bytes[at + 1] as u16)
}

/// Copies `count` bytes from `from[at..]` to `to[start..]`.
fn copy(to: &mut [u8], start: usize, from: &[u8], at: usize, count: usize) {
    let mut i = 0;
    while i < count {
        to[start + i] = from[at + i];
        i += 1;
    }
}

/// The first part of a ciphertext, from the message `u`, the seed and the public key: c1 is
/// Pack(S' A + E') and c2 is Pack(S' B + E'' + Encode(u)). Writes 21632 bytes of `ct`.
fn encrypt(public_key: &[u8; PUBLIC_KEY_SIZE], u: &[u8; 32], seed_se: &[u8; 64], ct: &mut [u8; CIPHERTEXT_SIZE]) {
    let mut input = [0u8; 65];
    input[0] = 0x96;
    copy(&mut input, 1, seed_se, 0, 64);
    let mut random = [0u8; 43136]; // S', E' and E''
    sha3::shake256(&input, &mut random);
    let mut sp = [0u16; NARROW];
    let mut ep = [0u16; NARROW];
    sample_narrow(&random, 0, &mut sp);
    sample_narrow(&random, NARROW_BYTES, &mut ep);

    let mut seed_a = [0u8; SEED_A];
    copy(&mut seed_a, 0, public_key, 0, SEED_A);
    let mut bp = [0u16; NARROW];
    s_times_a(&seed_a, &sp, &ep, &mut bp);
    let mut i = 0;
    while i < NARROW {
        pack(bp[i], ct, 2 * i);
        i += 1;
    }

    let mut k = 0;
    while k < NBAR {
        let mut l = 0;
        while l < NBAR {
            let at = k * NBAR + l;
            let from = 2 * NARROW_BYTES + 2 * at;
            let mut sum = sample((random[from] as u16) | ((random[from + 1] as u16) << 8));
            let mut i = 0;
            while i < N {
                let b = unpack(public_key, SEED_A + 2 * (i * NBAR + l));
                sum = sum.wrapping_add(sp[k * N + i].wrapping_mul(b));
                i += 1;
            }
            // Encode: four bits of u in the top four of each entry, low nibble first.
            let nibble = (u[at / 2] >> (4 * (at % 2))) & 0xf;
            pack(sum.wrapping_add((nibble as u16) << 12), ct, NARROW_BYTES + 2 * at);
            l += 1;
        }
        k += 1;
    }
}

/// SHAKE256(pkh ‖ u ‖ salt), split into seedSE and k.
fn derive(pkh: &[u8], pkh_at: usize, u: &[u8; 32], salt: &[u8], salt_at: usize) -> ([u8; 64], [u8; 32]) {
    let mut input = [0u8; 128];
    copy(&mut input, 0, pkh, pkh_at, 32);
    copy(&mut input, 32, u, 0, 32);
    copy(&mut input, 64, salt, salt_at, 64);
    let mut out = [0u8; 96];
    sha3::shake256(&input, &mut out);
    let mut seed_se = [0u8; 64];
    let mut k = [0u8; 32];
    copy(&mut seed_se, 0, &out, 0, 64);
    copy(&mut k, 0, &out, 64, 32);
    (seed_se, k)
}

/// SHAKE256(ciphertext ‖ k): the ciphertext holds the salt.
fn shared_secret(ct: &[u8; CIPHERTEXT_SIZE], k: &[u8; 32], secret: &mut [u8; SHARED_SECRET_SIZE]) {
    let mut input = [0u8; 21728];
    copy(&mut input, 0, ct, 0, CIPHERTEXT_SIZE);
    copy(&mut input, CIPHERTEXT_SIZE, k, 0, 32);
    sha3::shake256(&input, secret);
}

/// Makes a key pair from fresh `random`: s ‖ seedSE ‖ z.
pub fn generate(random: &[u8; KEYGEN_RANDOM_SIZE], public_key: &mut [u8; PUBLIC_KEY_SIZE], secret_key: &mut [u8; SECRET_KEY_SIZE]) {
    let mut z = [0u8; 16];
    copy(&mut z, 0, random, 96, 16);
    let mut seed_a = [0u8; SEED_A];
    sha3::shake256(&z, &mut seed_a);

    let mut input = [0u8; 65];
    input[0] = 0x5f;
    copy(&mut input, 1, random, 32, 64);
    let mut bytes = [0u8; 43008]; // S and E
    sha3::shake256(&input, &mut bytes);
    let mut st = [0u16; NARROW];
    let mut e = [0u16; NARROW];
    sample_narrow(&bytes, 0, &mut st);
    sample_narrow(&bytes, NARROW_BYTES, &mut e);

    let mut b = [0u16; NARROW];
    a_times_s(&seed_a, &st, &e, &mut b);
    copy(public_key, 0, &seed_a, 0, SEED_A);
    let mut i = 0;
    while i < NARROW {
        pack(b[i], public_key, SEED_A + 2 * i);
        i += 1;
    }

    // s ‖ public key ‖ S transposed, the low byte of each entry first ‖ SHAKE256(public key).
    copy(secret_key, 0, random, 0, 32);
    copy(secret_key, 32, public_key, 0, PUBLIC_KEY_SIZE);
    let mut i = 0;
    while i < NARROW {
        secret_key[21552 + 2 * i] = (st[i] & 0xff) as u8;
        secret_key[21553 + 2 * i] = (st[i] >> 8) as u8;
        i += 1;
    }
    let mut pkh = [0u8; 32];
    sha3::shake256(public_key, &mut pkh);
    copy(secret_key, 43056, &pkh, 0, 32);
}

/// Makes a shared secret and its ciphertext from fresh `random`: u ‖ salt. Every string of
/// the right length is a public key, so there is nothing to refuse.
pub fn encapsulate(public_key: &[u8; PUBLIC_KEY_SIZE], random: &[u8; ENCAPS_RANDOM_SIZE], ct: &mut [u8; CIPHERTEXT_SIZE], secret: &mut [u8; SHARED_SECRET_SIZE]) {
    let mut pkh = [0u8; 32];
    sha3::shake256(public_key, &mut pkh);
    let mut u = [0u8; 32];
    copy(&mut u, 0, random, 0, 32);
    let (seed_se, k) = derive(&pkh, 0, &u, random, 32);
    encrypt(public_key, &u, &seed_se, ct);
    copy(ct, 21632, random, 32, 64);
    shared_secret(ct, &k, secret);
}

/// Recovers the shared secret. A ciphertext that `encapsulate` did not make gives an
/// unrelated secret and no sign of it (implicit rejection).
pub fn decapsulate(secret_key: &[u8; SECRET_KEY_SIZE], ct: &[u8; CIPHERTEXT_SIZE], secret: &mut [u8; SHARED_SECRET_SIZE]) {
    // u' = Decode(C - B' S).
    let mut u = [0u8; 32];
    let mut k = 0;
    while k < NBAR {
        let mut l = 0;
        while l < NBAR {
            let at = k * NBAR + l;
            let mut m = unpack(ct, NARROW_BYTES + 2 * at);
            let mut i = 0;
            while i < N {
                let key_at = 21552 + 2 * (l * N + i);
                let s = (secret_key[key_at] as u16) | ((secret_key[key_at + 1] as u16) << 8);
                m = m.wrapping_sub(unpack(ct, 2 * (k * N + i)).wrapping_mul(s));
                i += 1;
            }
            // The nearest multiple of 2^12, as four bits.
            let nibble = (m.wrapping_add(0x800) >> 12) as u8;
            u[at / 2] |= nibble << (4 * (at % 2));
            l += 1;
        }
        k += 1;
    }

    // Encrypt again, and compare every byte whatever the earlier ones were.
    let mut public_key = [0u8; PUBLIC_KEY_SIZE];
    copy(&mut public_key, 0, secret_key, 32, PUBLIC_KEY_SIZE);
    let (seed_se, good) = derive(secret_key, 43056, &u, ct, 21632);
    let mut again = [0u8; CIPHERTEXT_SIZE];
    encrypt(&public_key, &u, &seed_se, &mut again);
    let mut differs = 0u8;
    let mut i = 0;
    while i < 21632 {
        differs |= ct[i] ^ again[i];
        i += 1;
    }

    // k' if they agree, and the key's own secret s if not.
    let mask = ((differs as u16).wrapping_sub(1) >> 8) as u8;
    let mut chosen = [0u8; 32];
    let mut i = 0;
    while i < 32 {
        chosen[i] = (good[i] & mask) | (secret_key[i] & !mask);
        i += 1;
    }
    shared_secret(ct, &chosen, secret);
}
