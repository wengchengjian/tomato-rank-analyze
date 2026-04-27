use std::collections::HashMap;

fn rc4_encrypt(plaintext: &str, key: &str) -> Vec<u8> {
    let mut s: Vec<u8> = (0u8..=255).collect();
    let key_bytes: Vec<u8> = key.bytes().collect();
    let mut j: u8 = 0;
    for i in 0..256 {
        j = j
            .wrapping_add(s[i])
            .wrapping_add(key_bytes[i % key_bytes.len()]);
        s.swap(i, j as usize);
    }

    let mut ii: u8 = 0;
    let mut jj: u8 = 0;
    let plaintext_bytes: Vec<u8> = plaintext.bytes().collect();
    let mut cipher = Vec::with_capacity(plaintext_bytes.len());
    for &byte in &plaintext_bytes {
        ii = ii.wrapping_add(1);
        jj = jj.wrapping_add(s[ii as usize]);
        s.swap(ii as usize, jj as usize);
        let t = s[ii as usize].wrapping_add(s[jj as usize]);
        cipher.push(s[t as usize] ^ byte);
    }
    cipher
}

fn left_rotate(e: u32, r: u32) -> u32 {
    e.rotate_left(r % 32)
}

fn sm3_ff(e: usize) -> u32 {
    if e < 16 {
        2043430169
    } else if e < 64 {
        2055708042
    } else {
        0
    }
}

fn sm3_pp(e: usize, r: u32, t: u32, n: u32) -> u32 {
    if e < 16 {
        r ^ t ^ n
    } else if e < 64 {
        (r & t) | (r & n) | (t & n)
    } else {
        0
    }
}

fn sm3_gg(e: usize, r: u32, t: u32, n: u32) -> u32 {
    if e < 16 {
        r ^ t ^ n
    } else if e < 64 {
        (r & t) | (!r & n)
    } else {
        0
    }
}

fn sm3_compress_block(reg: &[u32; 8], t: &[u8]) -> [u32; 8] {
    let mut w = [0u32; 132];
    for i in 0..16 {
        w[i] = ((t[4 * i] as u32) << 24)
            | ((t[4 * i + 1] as u32) << 16)
            | ((t[4 * i + 2] as u32) << 8)
            | (t[4 * i + 3] as u32);
    }
    for n in 16..68 {
        let a = w[n - 16] ^ w[n - 9] ^ left_rotate(w[n - 3], 15);
        let a = a ^ left_rotate(a, 15) ^ left_rotate(a, 23);
        w[n] = a ^ left_rotate(w[n - 13], 7) ^ w[n - 6];
    }
    for n in 0..64 {
        w[n + 68] = w[n] ^ w[n + 4];
    }

    let mut v = *reg;
    for c in 0..64 {
        let ss1 = left_rotate(v[0], 12)
            .wrapping_add(v[4])
            .wrapping_add(left_rotate(sm3_ff(c), c as u32));
        let ss1 = left_rotate(ss1, 7) ^ left_rotate(v[0], 12);
        let tt1 = sm3_pp(c, v[0], v[1], v[2])
            .wrapping_add(v[3])
            .wrapping_add(ss1)
            .wrapping_add(w[c + 68]);
        let tt2 = sm3_gg(c, v[4], v[5], v[6])
            .wrapping_add(v[7])
            .wrapping_add(ss1.wrapping_add(left_rotate(v[0], 12)))
            .wrapping_add(w[c]);
        v[3] = v[2];
        v[2] = left_rotate(v[1], 9);
        v[1] = v[0];
        v[0] = tt1;
        v[7] = v[6];
        v[6] = left_rotate(v[5], 19);
        v[5] = v[4];
        v[4] = tt2 ^ left_rotate(tt2, 9) ^ left_rotate(tt2, 17);
    }
    let mut result = *reg;
    for i in 0..8 {
        result[i] ^= v[i];
    }
    result
}

struct SM3 {
    reg: [u32; 8],
    chunk: Vec<u8>,
    size: usize,
}

impl SM3 {
    fn new() -> Self {
        SM3 {
            reg: [
                1937774191, 1226093241, 388252375, 3666478592, 2842636476, 372324522, 3817729613,
                2969243214,
            ],
            chunk: Vec::new(),
            size: 0,
        }
    }

    fn reset(&mut self) {
        self.reg = [
            1937774191, 1226093241, 388252375, 3666478592, 2842636476, 372324522, 3817729613,
            2969243214,
        ];
        self.chunk.clear();
        self.size = 0;
    }

    fn write_str(&mut self, e: &str) {
        let encoded: Vec<u8> = url_encode_bytes(e);
        self.write_bytes(&encoded);
    }

    fn write_bytes(&mut self, a: &[u8]) {
        self.size += a.len();

        if self.chunk.len() + a.len() < 64 {
            self.chunk.extend_from_slice(a);
            return;
        }

        let fill = 64 - self.chunk.len();
        self.chunk.extend_from_slice(&a[..fill]);
        self.reg = sm3_compress_block(&self.reg, &self.chunk);
        self.chunk.clear();

        let mut offset = fill;
        while offset + 64 <= a.len() {
            self.reg = sm3_compress_block(&self.reg, &a[offset..offset + 64]);
            offset += 64;
        }

        if offset < a.len() {
            self.chunk.extend_from_slice(&a[offset..]);
        }
    }

    fn write_u8_array(&mut self, a: &[u8]) {
        self.write_bytes(a);
    }

    fn _fill(&mut self) {
        let bit_len = 8 * self.size as u64;
        self.chunk.push(128);
        while self.chunk.len() % 64 < 56 {
            self.chunk.push(0);
        }
        let hi = (bit_len >> 32) as u32;
        let lo = (bit_len & 0xFFFFFFFF) as u32;
        self.chunk.push((hi >> 24) as u8);
        self.chunk.push((hi >> 16) as u8);
        self.chunk.push((hi >> 8) as u8);
        self.chunk.push(hi as u8);
        self.chunk.push((lo >> 24) as u8);
        self.chunk.push((lo >> 16) as u8);
        self.chunk.push((lo >> 8) as u8);
        self.chunk.push(lo as u8);
    }

    fn sum_hex(&mut self, input: &str) -> String {
        self.reset();
        self.write_str(input);
        self._fill();
        let chunks: Vec<Vec<u8>> = self.chunk.chunks(64).map(|c| c.to_vec()).collect();
        for ch in &chunks {
            if ch.len() == 64 {
                self.reg = sm3_compress_block(&self.reg, ch);
            }
        }
        let mut hex = String::new();
        for &r in &self.reg {
            hex.push_str(&format!("{:08x}", r));
        }
        self.reset();
        hex
    }

    fn sum_bytes(&mut self, input: &str) -> Vec<u8> {
        self.reset();
        self.write_str(input);
        self._fill();
        let chunks: Vec<Vec<u8>> = self.chunk.chunks(64).map(|c| c.to_vec()).collect();
        for ch in &chunks {
            if ch.len() == 64 {
                self.reg = sm3_compress_block(&self.reg, ch);
            }
        }
        let result = reg_to_bytes(&self.reg);
        self.reset();
        result
    }

    fn sum_bytes_from_bytes(&mut self, input: &[u8]) -> Vec<u8> {
        self.reset();
        self.write_u8_array(input);
        self._fill();
        let chunks: Vec<Vec<u8>> = self.chunk.chunks(64).map(|c| c.to_vec()).collect();
        for ch in &chunks {
            if ch.len() == 64 {
                self.reg = sm3_compress_block(&self.reg, ch);
            }
        }
        let result = reg_to_bytes(&self.reg);
        self.reset();
        result
    }
}

fn reg_to_bytes(reg: &[u32; 8]) -> Vec<u8> {
    let mut result = vec![0u8; 32];
    for f in 0..8 {
        let c = reg[f];
        result[4 * f] = ((c >> 24) & 0xFF) as u8;
        result[4 * f + 1] = ((c >> 16) & 0xFF) as u8;
        result[4 * f + 2] = ((c >> 8) & 0xFF) as u8;
        result[4 * f + 3] = (c & 0xFF) as u8;
    }
    result
}

fn url_encode_bytes(s: &str) -> Vec<u8> {
    let mut result = Vec::new();
    for b in s.bytes() {
        if (b as char).is_ascii_alphanumeric() || b" -_.~".contains(&b) {
            result.push(b);
        } else {
            result.push(b'%');
            result.push(hex_digit(b >> 4));
            result.push(hex_digit(b & 0x0F));
        }
    }
    result
}

fn hex_digit(n: u8) -> u8 {
    if n < 10 {
        b'0' + n
    } else {
        b'A' + n - 10
    }
}

fn result_encrypt(long_str: &[u8], table_name: &str) -> String {
    let tables: HashMap<&str, &str> = [
        (
            "s0",
            "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/=",
        ),
        (
            "s1",
            "Dkdpgh4ZKsQB80/Mfvw36XI1R25+WUAlEi7NLboqYTOPuzmFjJnryx9HVGcaStCe=",
        ),
        (
            "s2",
            "Dkdpgh4ZKsQB80/Mfvw36XI1R25-WUAlEi7NLboqYTOPuzmFjJnryx9HVGcaStCe=",
        ),
        (
            "s3",
            "ckdp1h4ZKsUB80/Mfvw36XIgR25+WQAlEi7NLboqYTOPuzmFjJnryx9HVGDaStCe",
        ),
        (
            "s4",
            "Dkdpgh2ZmsQB80/MfvV36XI1R45-WUAlEixNLwoqYTOPuzKFjJnry79HbGcaStCe",
        ),
    ]
    .iter()
    .cloned()
    .collect();

    let table = tables.get(table_name).unwrap_or(&tables["s0"]);
    let masks: [u32; 3] = [16515072, 258048, 4032];

    let mut result = String::new();
    let chunks = long_str.len() / 3;

    for round in 0..chunks {
        let r = round * 3;
        let long_int: u32 = ((long_str[r] as u32) << 16)
            | ((long_str[r + 1] as u32) << 8)
            | (long_str[r + 2] as u32);

        for key in 0..4u32 {
            let temp_int = match key {
                0 => (long_int & masks[0]) >> 18,
                1 => (long_int & masks[1]) >> 12,
                2 => (long_int & masks[2]) >> 6,
                3 => long_int & 63,
                _ => 0,
            };
            if let Some(c) = table.chars().nth(temp_int as usize) {
                result.push(c);
            }
        }
    }

    result
}

fn gener_random(random: u32, option: [u8; 2]) -> [u8; 4] {
    [
        ((random & 0xFF & 0xAA) | (option[0] as u32 & 0x55)) as u8,
        ((random & 0xFF & 0x55) | (option[0] as u32 & 0xAA)) as u8,
        (((random >> 8) & 0xFF & 0xAA) | (option[1] as u32 & 0x55)) as u8,
        (((random >> 8) & 0xFF & 0x55) | (option[1] as u32 & 0xAA)) as u8,
    ]
}

fn generate_rc4_bb_str(
    url_search_params: &str,
    user_agent: &str,
    window_env_str: &str,
    suffix: &str,
    args: [u32; 3],
) -> Vec<u8> {
    let mut sm3 = SM3::new();

    let start_time_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u32;

    let url_hash_hex = sm3.sum_hex(url_search_params);
    let url_search_params_list = sm3.sum_bytes(&url_hash_hex);

    let cus_hash_hex = sm3.sum_hex(suffix);
    let cus_list = sm3.sum_bytes(&cus_hash_hex);

    let rc4_key: Vec<u8> = vec![0x01, 0x00, 0x0E];
    let rc4_encrypted_ua = rc4_encrypt(user_agent, &String::from_utf8_lossy(&rc4_key));
    let ua_base64 = result_encrypt(&rc4_encrypted_ua, "s3");
    let ua_list = sm3.sum_bytes_from_bytes(ua_base64.as_bytes());

    let end_time_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u32;

    let mut b: HashMap<usize, u32> = HashMap::new();
    b.insert(8, 3);
    b.insert(10, end_time_ms);
    b.insert(16, start_time_ms);
    b.insert(18, 44);

    b.insert(20, (b[&16] >> 24) & 0xFF);
    b.insert(21, (b[&16] >> 16) & 0xFF);
    b.insert(22, (b[&16] >> 8) & 0xFF);
    b.insert(23, b[&16] & 0xFF);
    b.insert(24, ((b[&16] as u64 / 0x100000000u64) & 0xFF) as u32);
    b.insert(25, ((b[&16] as u64 / 0x100000000u64 / 0x100) & 0xFF) as u32);

    b.insert(26, (args[0] >> 24) & 0xFF);
    b.insert(27, (args[0] >> 16) & 0xFF);
    b.insert(28, (args[0] >> 8) & 0xFF);
    b.insert(29, args[0] & 0xFF);

    b.insert(30, (args[1] / 256) & 0xFF);
    b.insert(31, args[1] % 256);
    b.insert(32, (args[1] >> 24) & 0xFF);
    b.insert(33, (args[1] >> 16) & 0xFF);

    b.insert(34, (args[2] >> 24) & 0xFF);
    b.insert(35, (args[2] >> 16) & 0xFF);
    b.insert(36, (args[2] >> 8) & 0xFF);
    b.insert(37, args[2] & 0xFF);

    b.insert(38, url_search_params_list[21] as u32);
    b.insert(39, url_search_params_list[22] as u32);

    b.insert(40, cus_list[21] as u32);
    b.insert(41, cus_list[22] as u32);

    b.insert(42, ua_list[23] as u32);
    b.insert(43, ua_list[24] as u32);

    b.insert(44, (b[&10] >> 24) & 0xFF);
    b.insert(45, (b[&10] >> 16) & 0xFF);
    b.insert(46, (b[&10] >> 8) & 0xFF);
    b.insert(47, b[&10] & 0xFF);
    b.insert(48, b[&8]);
    b.insert(49, ((b[&10] as u64 / 0x100000000u64) & 0xFF) as u32);
    b.insert(50, ((b[&10] as u64 / 0x100000000u64 / 0x100) & 0xFF) as u32);

    let page_id: u32 = 6241;
    let aid: u32 = 6383;

    b.insert(51, page_id);
    b.insert(52, (page_id >> 24) & 0xFF);
    b.insert(53, (page_id >> 16) & 0xFF);
    b.insert(54, (page_id >> 8) & 0xFF);
    b.insert(55, page_id & 0xFF);

    b.insert(56, aid);
    b.insert(57, aid & 0xFF);
    b.insert(58, (aid >> 8) & 0xFF);
    b.insert(59, (aid >> 16) & 0xFF);
    b.insert(60, (aid >> 24) & 0xFF);

    let window_env_bytes: Vec<u8> = window_env_str.bytes().collect();
    let env_len = window_env_bytes.len() as u32;
    b.insert(64, env_len);
    b.insert(65, env_len & 0xFF);
    b.insert(66, (env_len >> 8) & 0xFF);

    b.insert(69, 0u32);
    b.insert(70, 0u32);
    b.insert(71, 0u32);

    b.insert(
        72,
        b[&18]
            ^ b[&20]
            ^ b[&26]
            ^ b[&30]
            ^ b[&38]
            ^ b[&40]
            ^ b[&42]
            ^ b[&21]
            ^ b[&27]
            ^ b[&31]
            ^ b[&35]
            ^ b[&39]
            ^ b[&41]
            ^ b[&43]
            ^ b[&22]
            ^ b[&28]
            ^ b[&32]
            ^ b[&36]
            ^ b[&23]
            ^ b[&29]
            ^ b[&33]
            ^ b[&37]
            ^ b[&44]
            ^ b[&45]
            ^ b[&46]
            ^ b[&47]
            ^ b[&48]
            ^ b[&49]
            ^ b[&50]
            ^ b[&24]
            ^ b[&25]
            ^ b[&52]
            ^ b[&53]
            ^ b[&54]
            ^ b[&55]
            ^ b[&57]
            ^ b[&58]
            ^ b[&59]
            ^ b[&60]
            ^ b[&65]
            ^ b[&66]
            ^ b[&70]
            ^ b[&71],
    );

    let bb_order: [usize; 44] = [
        18, 20, 52, 26, 30, 34, 58, 38, 40, 53, 42, 21, 27, 54, 55, 31, 35, 57, 39, 41, 43, 22, 28,
        32, 60, 36, 23, 29, 33, 37, 44, 45, 59, 46, 47, 48, 49, 50, 24, 25, 65, 66, 70, 71,
    ];

    let mut bb: Vec<u8> = Vec::with_capacity(bb_order.len() + window_env_bytes.len() + 1);
    for &idx in &bb_order {
        bb.push(*b.get(&idx).unwrap_or(&0) as u8);
    }
    bb.extend_from_slice(&window_env_bytes);
    bb.push(*b.get(&72).unwrap_or(&0) as u8);

    let rc4_key_byte = vec![121u8];
    rc4_encrypt(
        &String::from_utf8_lossy(&bb),
        &String::from_utf8_lossy(&rc4_key_byte),
    )
}

fn generate_random_str() -> Vec<u8> {
    let mut result = Vec::with_capacity(12);
    let r1 = (rand::random::<f64>() * 10000.0) as u32;
    result.extend_from_slice(&gener_random(r1, [3, 45]));
    let r2 = (rand::random::<f64>() * 10000.0) as u32;
    result.extend_from_slice(&gener_random(r2, [1, 0]));
    let r3 = (rand::random::<f64>() * 10000.0) as u32;
    result.extend_from_slice(&gener_random(r3, [1, 5]));
    result
}

pub fn generate_a_bogus(url_search_params: &str, user_agent: &str) -> String {
    let random_str = generate_random_str();
    let rc4_bb = generate_rc4_bb_str(
        url_search_params,
        user_agent,
        "1536|747|1536|834|0|30|0|0|1536|834|1536|864|1525|747|24|24|Win32",
        "cus",
        [0, 1, 14],
    );

    let mut combined = random_str;
    combined.extend_from_slice(&rc4_bb);

    result_encrypt(&combined, "s4") + "="
}
