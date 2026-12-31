//! Within a NAL, the bytes `00 00 00/01/02/03` can't appear, so encoders insert an
//! emulation-prevention `03`: `00 00 03 00/01/02/03`. RBSP is the NAL without those bytes.

/// `nal_unit_type`, from H.265 Table 7-1.
pub const NAL_VPS: u8 = 32;
pub const NAL_SPS: u8 = 33;
pub const NAL_PPS: u8 = 34;
pub const NAL_PREFIX_SEI: u8 = 39;
pub const NAL_SUFFIX_SEI: u8 = 40;

/// `BLA_W_LP`.
pub const NAL_IRAP_FIRST: u8 = 16;
/// `RSV_IRAP_VCL23`. H.265 defines an IRAP picture as any VCL NAL in `BLA_W_LP..=RSV_IRAP_VCL23`.
pub const NAL_IRAP_LAST: u8 = 23;

/// Offsets index the original buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Nal {
    pub start_code: usize,
    pub header: usize,
    /// Exclusive.
    pub end: usize,
    pub nal_type: u8,
}

impl Nal {
    pub fn is_vcl(&self) -> bool {
        self.nal_type <= 31
    }

    /// Intra Random Access Point: a picture a decoder can start from.
    pub fn is_irap(&self) -> bool {
        (NAL_IRAP_FIRST..=NAL_IRAP_LAST).contains(&self.nal_type)
    }

    /// Reads `first_slice_segment_in_pic_flag`, the top bit after the 2-byte NAL header. A VCL NAL
    /// header never starts with `00 00`, so that byte is never an emulation-prevention byte.
    pub fn is_first_slice(&self, buf: &[u8]) -> bool {
        self.is_vcl() && buf.get(self.header + 2).is_some_and(|b| b & 0x80 != 0)
    }

    /// With the 2-byte header, without the start code.
    pub fn raw<'a>(&self, buf: &'a [u8]) -> &'a [u8] {
        &buf[self.header..self.end]
    }
}

/// A `00` right before `00 00 01` belongs to the start code, so the previous NAL's `end` excludes
/// it.
pub fn find_nals(buf: &[u8]) -> Vec<Nal> {
    // (start_code_offset, header_offset) for each start code.
    let mut codes: Vec<(usize, usize)> = Vec::new();
    let mut i = 0usize;
    while i + 3 <= buf.len() {
        if buf[i] == 0 && buf[i + 1] == 0 && buf[i + 2] == 1 {
            let mut sc = i;
            if sc > 0 && buf[sc - 1] == 0 {
                sc -= 1; // four-byte start code 00 00 00 01
            }
            codes.push((sc, i + 3));
            i += 3;
        } else {
            i += 1;
        }
    }

    let mut nals = Vec::with_capacity(codes.len());
    for (idx, &(start_code, header)) in codes.iter().enumerate() {
        let end = codes
            .get(idx + 1)
            .map_or(buf.len(), |&(next_sc, _)| next_sc);
        let nal_type = buf.get(header).map_or(0, |b| (b >> 1) & 0x3F);
        nals.push(Nal {
            start_code,
            header,
            end,
            nal_type,
        });
    }
    nals
}

/// A `03` after `00 00` is dropped when a byte `<= 03` follows or the unit ends.
pub fn remove_emulation_prevention(nal: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(nal.len());
    let mut zeros = 0u32; // consecutive 0x00 already pushed to `out`
    let mut i = 0usize;
    while i < nal.len() {
        let b = nal[i];
        if zeros >= 2 && b == 0x03 && nal.get(i + 1).is_none_or(|&n| n <= 0x03) {
            zeros = 0;
            i += 1;
            continue;
        }
        out.push(b);
        if b == 0 {
            zeros += 1;
        } else {
            zeros = 0;
        }
        i += 1;
    }
    out
}

pub fn add_emulation_prevention(rbsp: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(rbsp.len() + rbsp.len() / 64 + 1);
    let mut zeros = 0u32; // consecutive trailing 0x00 in `out`
    for &b in rbsp {
        if zeros == 2 && b <= 0x03 {
            out.push(0x03);
            zeros = 0;
        }
        out.push(b);
        if b == 0 {
            zeros += 1;
        } else {
            zeros = 0;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_three_and_four_byte_start_codes() {
        let mut buf = Vec::new();
        buf.extend_from_slice(&[0x00, 0x00, 0x00, 0x01, 0x40, 0x01, 0xAA]); // type 32 (VPS)
        buf.extend_from_slice(&[0x00, 0x00, 0x01, 0x42, 0x01, 0xBB]); // type 33 (SPS)
        buf.extend_from_slice(&[0x00, 0x00, 0x00, 0x01, 0x26, 0x01, 0xCC]); // type 19 (IDR, VCL)

        let nals = find_nals(&buf);
        assert_eq!(nals.len(), 3);
        assert_eq!(nals[0].nal_type, NAL_VPS);
        assert_eq!(nals[1].nal_type, NAL_SPS);
        assert!(nals[2].is_vcl());
        assert_eq!(nals[1].raw(&buf), &[0x42, 0x01, 0xBB]);
    }

    #[test]
    fn emulation_prevention_roundtrip() {
        let rbsp = vec![
            0x00, 0x00, 0x00, // -> 00 00 03 00
            0x00, 0x00, 0x01, // -> 00 00 03 01
            0x00, 0x00, 0x02, // -> 00 00 03 02
            0x00, 0x00, 0x03, // -> 00 00 03 03
            0xFF, 0x00, 0x00, 0xAB, // no insertion (AB > 03)
            0x00, 0x00, // trailing zeros, no following byte
        ];
        let wire = add_emulation_prevention(&rbsp);
        assert!(wire.windows(4).any(|w| w == [0x00, 0x00, 0x03, 0x00]));
        assert_eq!(remove_emulation_prevention(&wire), rbsp);
    }

    #[test]
    fn add_does_not_touch_safe_sequences() {
        let rbsp = vec![0x12, 0x34, 0x00, 0x56, 0x00, 0x78];
        assert_eq!(add_emulation_prevention(&rbsp), rbsp);
    }

    #[test]
    fn remove_handles_consecutive_emulation_bytes() {
        // 00 00 03 03 03 -> after removing the first EPB: 00 00 03 03.
        let wire = vec![0x00, 0x00, 0x03, 0x03, 0x03];
        let rbsp = remove_emulation_prevention(&wire);
        assert_eq!(add_emulation_prevention(&rbsp), wire);
    }
}
