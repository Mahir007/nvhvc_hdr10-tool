//! HDR10's two static-metadata SEI messages (H.265 Annex D), in one prefix-SEI NAL. The bytes
//! returned are RBSP with the 2-byte NAL header, so the caller still has to add emulation
//! prevention.

pub const SEI_MASTERING_DISPLAY: u8 = 137;
pub const SEI_CONTENT_LIGHT_LEVEL: u8 = 144;

/// In the SEI's integer units: 0.00002 for chromaticity, 0.0001 cd/m² for luminance. The primaries
/// are in its order: green, blue, red.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MasteringDisplay {
    pub primaries_x: [u16; 3],
    pub primaries_y: [u16; 3],
    pub white_point_x: u16,
    pub white_point_y: u16,
    pub max_luminance: u32,
    pub min_luminance: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContentLightLevel {
    /// In cd/m².
    pub max_cll: u16,
    /// In cd/m².
    pub max_fall: u16,
}

pub fn build_hdr10_sei_rbsp(
    mastering: Option<&MasteringDisplay>,
    light_level: Option<&ContentLightLevel>,
) -> Option<Vec<u8>> {
    if mastering.is_none() && light_level.is_none() {
        return None;
    }

    // Prefix-SEI NAL header: forbidden_zero_bit=0, nal_unit_type=39, nuh_layer_id=0,
    // nuh_temporal_id_plus1=1  ->  0x4E 0x01.
    let mut nal = vec![0x4E, 0x01];

    if let Some(md) = mastering {
        let mut payload = Vec::with_capacity(24);
        for c in 0..3 {
            payload.extend_from_slice(&md.primaries_x[c].to_be_bytes());
            payload.extend_from_slice(&md.primaries_y[c].to_be_bytes());
        }
        payload.extend_from_slice(&md.white_point_x.to_be_bytes());
        payload.extend_from_slice(&md.white_point_y.to_be_bytes());
        payload.extend_from_slice(&md.max_luminance.to_be_bytes());
        payload.extend_from_slice(&md.min_luminance.to_be_bytes());
        debug_assert_eq!(payload.len(), 24);
        write_sei_message(&mut nal, SEI_MASTERING_DISPLAY, &payload);
    }

    if let Some(cll) = light_level {
        let mut payload = Vec::with_capacity(4);
        payload.extend_from_slice(&cll.max_cll.to_be_bytes());
        payload.extend_from_slice(&cll.max_fall.to_be_bytes());
        write_sei_message(&mut nal, SEI_CONTENT_LIGHT_LEVEL, &payload);
    }

    // rbsp_trailing_bits(): a stop bit, then zero padding. SEI payloads are byte-aligned, so it's
    // always 0x80.
    nal.push(0x80);
    Some(nal)
}

/// Walks the `sei_message()` loop of H.265 section 7.3.5.
pub fn rbsp_has_sei_payload(rbsp: &[u8], payload_type: u8) -> bool {
    let mut i = 2usize; // skip the 2-byte NAL header
    loop {
        // more_rbsp_data() is false once only rbsp_trailing_bits remain (a `0x80` byte-aligned
        // stop bit followed by zero padding).
        match rbsp.get(i) {
            None => break,
            Some(&0x80) if rbsp[i + 1..].iter().all(|&b| b == 0) => break,
            _ => {}
        }
        // payload_type and payload_size are each coded as 0xFF-extended byte runs.
        let Some(this_type) = read_ff_extended(rbsp, &mut i) else {
            break;
        };
        let Some(payload_size) = read_ff_extended(rbsp, &mut i) else {
            break;
        };
        if this_type == u32::from(payload_type) {
            return true;
        }
        i = i.saturating_add(payload_size as usize);
        if i > rbsp.len() {
            break;
        }
    }
    false
}

/// A run of `0xFF` bytes, then a final byte below 255. Saturates, so a long `0xFF` run in corrupt
/// input can't overflow.
fn read_ff_extended(buf: &[u8], i: &mut usize) -> Option<u32> {
    let mut value = 0u32;
    while buf.get(*i) == Some(&0xFF) {
        value = value.saturating_add(255);
        *i += 1;
    }
    let last = *buf.get(*i)?;
    *i += 1;
    Some(value.saturating_add(u32::from(last)))
}

fn write_sei_message(out: &mut Vec<u8>, payload_type: u8, payload: &[u8]) {
    write_ff_extended(out, u32::from(payload_type));
    write_ff_extended(out, payload.len() as u32);
    out.extend_from_slice(payload);
}

/// Writes a value as `floor(v / 255)` bytes of `0xFF` followed by `v % 255` (H.265 §7.3.5).
fn write_ff_extended(out: &mut Vec<u8>, mut value: u32) {
    while value >= 255 {
        out.push(0xFF);
        value -= 255;
    }
    out.push(value as u8);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hevc::nal::{add_emulation_prevention, remove_emulation_prevention};

    fn sample_md() -> MasteringDisplay {
        // x265: G(13250,34500)B(7500,3000)R(34000,16000)WP(15635,16450)L(10000000,1)
        MasteringDisplay {
            primaries_x: [13250, 7500, 34000],
            primaries_y: [34500, 3000, 16000],
            white_point_x: 15635,
            white_point_y: 16450,
            max_luminance: 10_000_000,
            min_luminance: 1,
        }
    }

    #[test]
    fn none_when_empty() {
        assert!(build_hdr10_sei_rbsp(None, None).is_none());
    }

    #[test]
    fn cll_only_layout() {
        let cll = ContentLightLevel {
            max_cll: 1000,
            max_fall: 400,
        };
        let nal = build_hdr10_sei_rbsp(None, Some(&cll)).unwrap();
        // header(2) + type(0x90) + size(0x04) + 4 payload + trailing(0x80) = 9 bytes.
        assert_eq!(
            nal,
            vec![0x4E, 0x01, 0x90, 0x04, 0x03, 0xE8, 0x01, 0x90, 0x80]
        );
    }

    #[test]
    fn md_message_has_type_137_size_24() {
        let nal = build_hdr10_sei_rbsp(Some(&sample_md()), None).unwrap();
        assert_eq!(&nal[0..2], &[0x4E, 0x01]);
        assert_eq!(nal[2], 137); // payload type
        assert_eq!(nal[3], 24); // payload size
        assert_eq!(*nal.last().unwrap(), 0x80); // rbsp_trailing_bits
        assert_eq!(nal.len(), 2 + 1 + 1 + 24 + 1);
    }

    #[test]
    fn both_messages_in_order() {
        let cll = ContentLightLevel {
            max_cll: 1000,
            max_fall: 400,
        };
        let nal = build_hdr10_sei_rbsp(Some(&sample_md()), Some(&cll)).unwrap();
        // header(2) + md(1+1+24) + cll(1+1+4) + trailing(1).
        assert_eq!(nal.len(), 2 + 26 + 6 + 1);
        assert_eq!(nal[2], 137);
        assert_eq!(nal[2 + 26], 144);
    }

    #[test]
    fn survives_emulation_prevention_roundtrip() {
        // min_luminance = 1 puts a literal 00 00 00 01 in the payload, which must be protected.
        let nal = build_hdr10_sei_rbsp(Some(&sample_md()), None).unwrap();
        let wire = add_emulation_prevention(&nal);
        assert!(!wire.windows(3).any(|w| w == [0x00, 0x00, 0x01]));
        assert_eq!(remove_emulation_prevention(&wire), nal);
    }

    #[test]
    fn detects_sei_payload_type() {
        let cll = ContentLightLevel {
            max_cll: 1000,
            max_fall: 400,
        };
        let md_only = build_hdr10_sei_rbsp(Some(&sample_md()), None).unwrap();
        let both = build_hdr10_sei_rbsp(Some(&sample_md()), Some(&cll)).unwrap();
        let cll_only = build_hdr10_sei_rbsp(None, Some(&cll)).unwrap();

        assert!(rbsp_has_sei_payload(&md_only, SEI_MASTERING_DISPLAY));
        assert!(rbsp_has_sei_payload(&both, SEI_MASTERING_DISPLAY));
        assert!(!rbsp_has_sei_payload(&cll_only, SEI_MASTERING_DISPLAY));
        assert!(rbsp_has_sei_payload(&both, SEI_CONTENT_LIGHT_LEVEL));
        assert!(rbsp_has_sei_payload(&cll_only, SEI_CONTENT_LIGHT_LEVEL));
        assert!(!rbsp_has_sei_payload(&md_only, SEI_CONTENT_LIGHT_LEVEL));
        // A bare prefix-SEI header with only trailing bits has no messages.
        assert!(!rbsp_has_sei_payload(
            &[0x4E, 0x01, 0x80],
            SEI_MASTERING_DISPLAY
        ));
    }
}
