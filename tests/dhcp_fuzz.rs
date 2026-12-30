//! Deterministic mutation fuzzing for DHCP wire parsers.

use kernel_net::dhcp::{DhcpHeader, DhcpOptions};

fn next(state: &mut u64) -> u64 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

fn random_bytes(state: &mut u64, max_len: usize) -> Vec<u8> {
    let len = (next(state) as usize) % (max_len + 1);
    let mut bytes = vec![0u8; len];
    for byte in &mut bytes {
        *byte = next(state) as u8;
    }
    bytes
}

#[test]
fn dhcp_parsers_survive_random_and_mutated_packets() {
    let mut state = 0x1234_5678_9abc_def1u64;
    let mut header = vec![0u8; DhcpHeader::LEN];
    header[0] = 2;
    header[2] = 6;
    let options = [
        53u8, 1, 2, 1, 4, 192, 168, 1, 1, 51, 4, 0, 0, 0, 60, 3, 4, 192, 168, 1, 2, 6, 8, 8, 8, 8,
        8, 4, 4, 54, 1, 2, 3, 255,
    ];

    for _ in 0..4000 {
        let packet = random_bytes(&mut state, 512);
        let _ = DhcpHeader::parse(&packet);
        let _ = DhcpOptions::parse(&packet);

        for seed in [&header[..], &options[..]] {
            let mut mutated = seed.to_vec();
            for _ in 0..4 {
                if mutated.is_empty() {
                    break;
                }
                let index = (next(&mut state) as usize) % mutated.len();
                mutated[index] = next(&mut state) as u8;
            }
            let _ = DhcpHeader::parse(&mutated);
            let _ = DhcpOptions::parse(&mutated);
        }
    }
}
