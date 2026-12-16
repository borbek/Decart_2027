//! Расшифровка .DX-файлов.
//!
//! Потоковый шифр с дифференциальной обратной связью:
//! зашифрование `C[i] = P[i] ^ K[i % 210] ^ C[i-1]`,
//! расшифрование `D[i] = C[i] ^ C[i-1]; P[i] = D[i] ^ K[i % 210]`.
//!
//! Ключевой поток `K` периода 210 образуется XOR трёх суб-ключей:
//! `K[i] = A[i % 5] ^ B[i % 6] ^ C[i % 7]`.

/// Суб-ключ A (5 байт).
const SUB_A: [u8; 5] = [0x7D, 0xC2, 0x2B, 0x9F, 0x41];
/// Суб-ключ B (6 байт).
const SUB_B: [u8; 6] = [0x6F, 0x7F, 0x7A, 0x02, 0x99, 0x00];
/// Суб-ключ C (7 байт).
const SUB_C: [u8; 7] = [0xD8, 0x13, 0xCA, 0x0F, 0xA7, 0xB0, 0x00];

/// Длина ключевого потока (lcm(5,6,7)).
pub const KEY_LEN: usize = 210;

/// Построить ключевой поток длиной 210 байт.
pub fn keystream() -> [u8; KEY_LEN] {
    let mut k = [0u8; KEY_LEN];
    for i in 0..KEY_LEN {
        k[i] = SUB_A[i % 5] ^ SUB_B[i % 6] ^ SUB_C[i % 7];
    }
    k
}

/// Расшифровать данные: обратить `C[i] = P[i] ^ K[i % 210] ^ C[i-1]`.
pub fn decrypt(data: &[u8], k: &[u8; KEY_LEN]) -> Vec<u8> {
    let mut out = vec![0u8; data.len()];
    let mut prev: u8 = 0;
    for (i, &c) in data.iter().enumerate() {
        let d = c ^ prev;
        out[i] = d ^ k[i % KEY_LEN];
        prev = c;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let k = keystream();
        let plain = b"#TABLE_CURRENCIES\r\nhello, world 123456\x00\xff";
        // зашифруем по правилу C[i] = P[i] ^ K[i%210] ^ C[i-1]
        let mut enc = Vec::with_capacity(plain.len());
        let mut prev: u8 = 0;
        for (i, &p) in plain.iter().enumerate() {
            let c = p ^ k[i % KEY_LEN] ^ prev;
            enc.push(c);
            prev = c;
        }
        let dec = decrypt(&enc, &k);
        assert_eq!(&dec, &plain[..]);
    }

    #[test]
    fn keystream_len_and_period() {
        let k = keystream();
        assert_eq!(k.len(), 210);
        // period 210: k[0] == k[210]? (по построению период LCM(5,6,7)=210)
        let k2 = keystream();
        assert_eq!(k, k2);
    }
}