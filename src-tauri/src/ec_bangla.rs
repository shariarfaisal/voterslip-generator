use std::collections::HashMap;

const REF_MARKER: char = '\u{E001}';

/// Parse ToUnicode CMap `beginbfrange` and `beginbfchar` entries from decompressed PDF CMap streams.
pub fn parse_tounicode_cmap(cmap_bytes: &[u8]) -> HashMap<u16, String> {
    let text = String::from_utf8_lossy(cmap_bytes);
    let mut map = HashMap::new();

    // Parse beginbfrange: <XXXX><YYYY><ZZZZ>
    let mut in_bfrange = false;
    let mut in_bfchar = false;

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.ends_with("beginbfrange") {
            in_bfrange = true;
            continue;
        }
        if line == "endbfrange" {
            in_bfrange = false;
            continue;
        }
        if line.ends_with("beginbfchar") {
            in_bfchar = true;
            continue;
        }
        if line == "endbfchar" {
            in_bfchar = false;
            continue;
        }

        if in_bfrange {
            let parts = extract_hex_tokens(line);
            if parts.len() >= 3 {
                if let (Ok(start), Ok(end), Ok(uni_start)) = (
                    u16::from_str_radix(&parts[0], 16),
                    u16::from_str_radix(&parts[1], 16),
                    u32::from_str_radix(&parts[2], 16),
                ) {
                    for g in start..=end {
                        let code = uni_start + (g - start) as u32;
                        if let Some(ch) = char::from_u32(code) {
                            map.insert(g, ch.to_string());
                        }
                    }
                }
            }
        } else if in_bfchar {
            let parts = extract_hex_tokens(line);
            if parts.len() >= 2 {
                if let Ok(gid) = u16::from_str_radix(&parts[0], 16) {
                    if let Some(s) = hex_to_utf16_string(&parts[1]) {
                        map.insert(gid, s);
                    }
                }
            }
        }
    }

    map
}

fn extract_hex_tokens(line: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_angle = false;
    for ch in line.chars() {
        match ch {
            '<' => {
                in_angle = true;
                current.clear();
            }
            '>' => {
                if in_angle {
                    tokens.push(current.clone());
                    in_angle = false;
                }
            }
            _ if in_angle && ch.is_ascii_hexdigit() => {
                current.push(ch);
            }
            _ => {}
        }
    }
    tokens
}

fn hex_to_utf16_string(hex: &str) -> Option<String> {
    if hex.len() % 4 != 0 || hex.is_empty() {
        return None;
    }
    let units: Vec<u16> = (0..hex.len())
        .step_by(4)
        .filter_map(|i| u16::from_str_radix(&hex[i..i + 4], 16).ok())
        .collect();
    String::from_utf16(&units).ok()
}

/// Fallback glyph ID mapping for Bangladesh Election Commission `Bangla` TrueType font
/// (Identity-H subset where conjuncts & pre-base vowel markers are omitted from ToUnicode).
pub fn ec_bangla_gid_fallback(gid: u16) -> Option<&'static str> {
    match gid {
        0x0003 => Some(" "),
        0x008c => Some("\u{09A8}\u{09CD}"), // ন্ (half-form ন)
        0x00cb => Some("\u{09CD}\u{09AF}"), // ্য (ya-phala)
        0x00ce => Some("\u{E001}"),         // REF_MARKER (র্)
        0x00cf => Some("\u{09C7}"),         // ে (pre-base)
        0x00d0 => Some("\u{09C8}"),         // ৈ (pre-base)
        0x00d1 => Some("ক্ক"),
        0x00d2 => Some("ক্ট"),
        0x00d4 => Some("ক্স"),
        0x00d7 => Some("ক্ত"),
        0x00d9 => Some("ক্ষ"),
        0x00e5 => Some("গ্র"),
        0x00ea => Some("ঙ্গ"),
        0x00ee => Some("চ্চ"),
        0x00ef => Some("চ্ছ"),
        0x00f5 => Some("জ্জ"),
        0x00fb => Some("ঞ্চ"),
        0x00fd => Some("ঞ্জ"),
        0x0100 => Some("ট্র"),
        0x0113 => Some("ত্ত"),
        0x0114 => Some("ত্র"),
        0x0117 => Some("দ্দ"),
        0x0119 => Some("দ্র"),
        0x011c => Some("দ্ধ"),
        0x0122 => Some("ন্ত"),
        0x0124 => Some("ন্দ"),
        0x0125 => Some("ন্ম"),
        0x0128 => Some("ন্ন"),
        0x0129 => Some("ন্স"),
        0x012f => Some("ন্য"),
        0x0132 => Some("প্প"),
        0x0133 => Some("প্ন"),
        0x0134 => Some("প্র"),
        0x013a => Some("ব্দ"),
        0x013c => Some("ব্ব"),
        0x013d => Some("ব্র"),
        0x0144 => Some("ম্ব"),
        0x0147 => Some("ম্ম"),
        0x014c => Some("ল্ল"),
        0x014f => Some("ল্ড"),
        0x0150 => Some("ল্প"),
        0x0154 => Some("শ্চ"),
        0x0157 => Some("শ্ম"),
        0x0158 => Some("শ্র"),
        0x015e => Some("স্ট"),
        0x0162 => Some("স্ট্র"),
        0x0169 => Some("স্ত"),
        0x016a => Some("স্থ"),
        0x016b => Some("স্ন"),
        0x016e => Some("স্ব"),
        0x016f => Some("স্ম"),
        0x0170 => Some("স্র"),
        0x0171 => Some("স্ত্র"),
        0x017d => Some("গু"),
        0x017e => Some("ন্ত"),
        0x017f => Some("নু"),
        0x0180 => Some("সু"),
        0x0181 => Some("রু"),
        0x0182 => Some("রূ"),
        0x0183 => Some("দু"),
        0x0184 => Some("শু"),
        0x0186 => Some("হু"),
        0x018e => Some("স্তু"),
        0x018f => Some("ন্দু"),
        0x01a3 => Some("কু"),
        _ => None,
    }
}

/// Decode a sequence of 16-bit big-endian CID/GIDs from a PDF `<...>` string into logical Unicode Bengali.
pub fn decode_ec_gids(gids: &[u16], cmap: &HashMap<u16, String>) -> String {
    let mut raw = String::new();
    for &g in gids {
        if let Some(s) = ec_bangla_gid_fallback(g) {
            raw.push_str(s);
        } else if let Some(s) = cmap.get(&g) {
            raw.push_str(s);
        } else if (0x0020..=0x007E).contains(&g) {
            raw.push(char::from_u32(g as u32).unwrap_or(' '));
        } else {
            raw.push_str(&format!("[{:04x}]", g));
        }
    }
    reorder_bangla_visual(&raw)
}

fn is_bangla_consonant(ch: char) -> bool {
    matches!(
        ch,
        '\u{0995}'..='\u{09B9}' | '\u{09DC}'..='\u{09DF}' | '\u{09CE}'
    )
}

fn is_pre_base_vowel(ch: char) -> bool {
    matches!(ch, '\u{09BF}' | '\u{09C7}' | '\u{09C8}')
}

/// Convert visual-order Bengali (pre-base `ি`/`ে`/`ৈ` and post-base `REF_MARKER` `র্`)
/// into proper logical Unicode NFC Bengali.
pub fn reorder_bangla_visual(input: &str) -> String {
    // Strip stray dotted circles (◌ U+25CC) used in EC PDFs around virama
    let cleaned: Vec<char> = input.chars().filter(|&c| c != '\u{25CC}').collect();

    // Pass 1: Resolve REF_MARKER (র্). It appears visually AFTER the base consonant/cluster it attaches to.
    let mut after_ref: Vec<char> = Vec::with_capacity(cleaned.len() + 8);
    for ch in cleaned {
        if ch == REF_MARKER {
            // Walk backwards in `after_ref` over the immediately preceding consonant cluster: C (্ C)*
            let mut pos = after_ref.len();
            // If there's a trailing matra/nukta before REF (rare, e.g. ি shouldn't be skipped, only consonants+virama)
            if pos > 0 && is_bangla_consonant(after_ref[pos - 1]) {
                pos -= 1;
                while pos >= 2
                    && after_ref[pos - 1] == '\u{09CD}'
                    && is_bangla_consonant(after_ref[pos - 2])
                {
                    pos -= 2;
                }
                after_ref.insert(pos, '\u{09CD}');
                after_ref.insert(pos, '\u{09B0}');
            } else {
                after_ref.push('\u{09B0}');
                after_ref.push('\u{09CD}');
            }
        } else {
            after_ref.push(ch);
        }
    }

    // Pass 2: Move pre-base vowel signs (ি U+09BF, ে U+09C7, ৈ U+09C8) after the following consonant cluster.
    let mut out = String::with_capacity(after_ref.len() * 3);
    let n = after_ref.len();
    let mut i = 0;

    while i < n {
        let ch = after_ref[i];
        if is_pre_base_vowel(ch) && i + 1 < n && is_bangla_consonant(after_ref[i + 1]) {
            // Consume full consonant cluster: C (্ C)*
            let mut j = i + 2;
            while j + 1 < n && after_ref[j] == '\u{09CD}' && is_bangla_consonant(after_ref[j + 1]) {
                j += 2;
            }
            // Handle trailing half-form virama + ya-phala/ra-phala if already emitted
            for k in (i + 1)..j {
                out.push(after_ref[k]);
            }
            // Check split-vowel merge: ে + া -> ো, ে + ৗ -> ৌ
            if ch == '\u{09C7}' && j < n && after_ref[j] == '\u{09BE}' {
                out.push('\u{09CB}'); // ো
                i = j + 1;
            } else if ch == '\u{09C7}' && j < n && after_ref[j] == '\u{09D7}' {
                out.push('\u{09CC}'); // ৌ
                i = j + 1;
            } else {
                out.push(ch);
                i = j;
            }
        } else {
            out.push(ch);
            i += 1;
        }
    }

    // Normalize decomposed Bengali nukta letters to canonical Unicode NFC
    out.replace("\u{09AF}\u{09BC}", "\u{09DF}")
        .replace("\u{09A1}\u{09BC}", "\u{09DC}")
        .replace("\u{09A2}\u{09BC}", "\u{09DD}")
}

/// Convert ASCII or Bengali digits inside a string to integer if possible.
pub fn parse_bn_or_ascii_int(s: &str) -> i64 {
    let ascii: String = s
        .chars()
        .filter_map(|c| match c {
            '0'..='9' => Some(c),
            '০'..='৯' => char::from_u32('0' as u32 + (c as u32 - '০' as u32)),
            _ => None,
        })
        .collect();
    ascii.parse::<i64>().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reorder_ref_and_vowels() {
        // নির্বাচন: ি ন ব REF া চ ন
        let s = format!("\u{09BF}নব{}াচন", REF_MARKER);
        assert_eq!(reorder_bangla_visual(&s), "নির্বাচন");

        // মোর্শেদা: ে ম া ে শ REF দ া
        let s2 = format!("\u{09C7}মা\u{09C7}শ{}দা", REF_MARKER);
        assert_eq!(reorder_bangla_visual(&s2), "মোর্শেদা");

        // দর্জি: দ ি জ REF
        let s3 = format!("দ\u{09BF}জ{}", REF_MARKER);
        assert_eq!(reorder_bangla_visual(&s3), "দর্জি");

        // নৌকা / পৌছা: ে প ৗ ছ া
        assert_eq!(reorder_bangla_visual("\u{09C7}প\u{09D7}ছা"), "পৌছা");
    }
}
