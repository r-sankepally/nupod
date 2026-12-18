// Persistent AirPods A2DP fix for the nano 7G (1.0.4 and 1.1.2): at boot (when the
// exploit glyph is rendered) write the 28-byte RTP-timestamp patch directly into osos
// .text using the CFF put/write primitive (no host, no SCSI command).
use crate::payload::exploit_config::ExploitConfig;
use crate::payload::{CffPayloadBuilder, Payload};

pub struct BtPatchPayload {
    /// 4-byte aligned base address: patch_site - 2 (1.0.4: 0x082b_2bb4, 1.1.2: 0x082b_2bd4).
    pub base: u32,
    /// Little-endian 16-bit halfword immediately before the 28-byte patch (at `base`).
    pub pre_halfword: u16,
    /// Little-endian 16-bit halfword immediately after the 28-byte patch (at `base + 0x1e`).
    pub post_halfword: u16,
}

impl Default for BtPatchPayload {
    /// Defaults to firmware 1.0.4 (37A40005) constants.
    fn default() -> Self {
        Self {
            base: 0x082b_2bb4,
            pre_halfword: 0x4925,
            post_halfword: 0xf8d4,
        }
    }
}

impl BtPatchPayload {
    pub fn new(base: u32, pre_halfword: u16, post_halfword: u16) -> Self {
        Self {
            base,
            pre_halfword,
            post_halfword,
        }
    }
}

impl Payload for BtPatchPayload {
    fn build_cff<Cfg: ExploitConfig>(&self, b: &mut CffPayloadBuilder) {
        // plenty of headroom for the blind writes
        b.index_write(Cfg::OFFSET_BUILDCHAR_LEN_PTR, i32::MAX as u32);

        // --- BT RTP-timestamp patch: 8 aligned words @ self.base ---
        // Preserves `pre_halfword` at `self.base` and `post_halfword` at `self.base + 0x1e`;
        // replaces the 28-byte VFP block with:
        //   ldr r0, [r1, #4]; add.w r0, r0, ip, lsl #7; str r0, [r1, #4]; nop * 10
        let bt_words: [u32; 8] = [
            0x6848_0000 | (self.pre_halfword as u32),
            0x10cc_eb00,
            0xbf00_6048,
            0xbf00_bf00,
            0xbf00_bf00,
            0xbf00_bf00,
            0xbf00_bf00,
            ((self.post_halfword as u32) << 16) | 0xbf00,
        ];
        // ONE base switch only. The CFF "set write base" writes array[OFFSET_BUILDCHAR_PTR];
        // after the first switch the array no longer points at the buildchar struct, so a
        // SECOND base switch would land at self.base+OFFSET_BUILDCHAR_PTR*4 (inside the BT code)
        // instead of the pointer slot. So we write exactly one region: the BT patch.
        b.index_write(Cfg::OFFSET_BUILDCHAR_PTR, self.base);
        for (idx, w) in bt_words.iter().enumerate() {
            b.index_write_array(idx as u16 + Cfg::BUILDCHAR_WRITE_OFFSET / 4, w.to_le_bytes());
        }
    }
}
