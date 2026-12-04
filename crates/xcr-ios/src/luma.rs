// ============================================================================================== //
//                          ..::-----::..                                                         //
//                    ..::--=============--::..                     CREDITS (XCR)                 //
//              ..::--=========================--::..               ----------------------------- //
//        ..::--=====================================--::..         PEOPLE * PROGRESS * SECURITY  //
//  ..::--==================-------------==================--::..                                 //
// :==================-------------------------==================:  INTEGRITY                     //
// :==============---------------------------------==============:  INNOVATION                    //
// :==========-----------------------------------------==========:  OPPORTUNITY FOR ALL           //
// :=========--------###---------------------###--------=========:                                //
// :=========-------#####-------------------#####-------=========:  SPDX-License-Identifier:      //
// :=========--------#####-----------------#####--------=========:  Apache-2.0                    //
// :=================#####=================#####=================:  Copyright (c) 2026 Credits    //
// :---------======###############################======---------:                                //
// :---------======###############################======---------:  ----------------------------- //
// :---------=======+++++#####+++++++++#####+++++=======---------:  nllv jpap lqxn dwdn uhlr xbci //
// :---------=============#####=======#####=============---------:  rbcv sxal cupc inxn zczz wjjy //
//  :---------========#########################========---------:   zlpn jdzq tmkj ggpe rxjt bwoe //
//  :---------=========#######################=========---------:   lnlk qsyw sbyw jrpd verh sjhs //
//  :----------=============######+######=============----------:   xgdo xgfu                     //
//   :----------=============###########=============----------:    ----------------------------- //
//    :----------=============#########=============----------:                                   //
//     :-----------============#######============-----------:       VALORES * CONNEXIO * AUCTIO  //
//      :-----------============#####============-----------:                                     //
//        :-----------===========###===========-----------:                                       //
//         :------------==========#==========------------:                                        //
//           :-------------===============-------------:                                          //
//             ::---------------=====---------------::                                            //
//                ::-------------------------------::                                             //
//                   ::-------------------------::                                                //
//                       :::---------------:::                                                    //
//                            :::::::::::                                                         //
// ============================================================================================== //

//! Copies the brightness (Y) plane of a camera frame into a tightly packed greyscale frame.
//!
//! A `CVPixelBuffer` plane is `height` rows, each `bytes_per_row` apart. Rows are padded for
//! alignment, so `bytes_per_row` is usually larger than the width. The sizes come from
//! CoreVideo and the camera pipeline and are not trusted: [`luma_span`] says how many bytes
//! of the plane the frame needs, with every multiplication checked, and nothing is read
//! beyond that. A zero size, a row shorter than the image or a size whose product overflows
//! gives `None` rather than a read past the buffer or a panic on the camera queue.
//!
//! This file has no `unsafe` and no Apple types, so its tests run on any computer.

/// The longest side accepted. The scanner asks for 640×480; this leaves room for any real
/// sensor while refusing sizes only a broken pipeline would report.
pub(crate) const MAX_SIDE: usize = 8192;

/// How many bytes, from the start of the plane, hold every pixel of a `width`×`height` image
/// whose rows are `bytes_per_row` apart: up to the last pixel of the last row, and no
/// further. `None` if the sizes can't describe a real plane.
pub(crate) fn luma_span(width: usize, height: usize, bytes_per_row: usize) -> Option<usize> {
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE || bytes_per_row < width {
        return None;
    }
    (height - 1).checked_mul(bytes_per_row)?.checked_add(width)
}

/// The plane as `width * height` bytes, row by row with the padding dropped. `plane` must
/// hold at least [`luma_span`] bytes.
pub(crate) fn pack_luma(
    width: usize,
    height: usize,
    bytes_per_row: usize,
    plane: &[u8],
) -> Option<Vec<u8>> {
    if plane.len() < luma_span(width, height, bytes_per_row)? {
        return None;
    }
    let mut out = Vec::with_capacity(width * height);
    for row in plane.chunks(bytes_per_row).take(height) {
        out.extend_from_slice(row.get(..width)?);
    }
    (out.len() == width * height).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padded_rows_are_copied_without_their_padding() {
        // 3×2 with 5 bytes per row: two padding bytes (9) after each row.
        let plane = [1, 2, 3, 9, 9, 4, 5, 6, 9, 9];
        assert_eq!(luma_span(3, 2, 5), Some(8));
        assert_eq!(pack_luma(3, 2, 5, &plane), Some(vec![1, 2, 3, 4, 5, 6]));
        // Only the span is needed: the last row's padding is never read.
        assert_eq!(
            pack_luma(3, 2, 5, &plane[..8]),
            Some(vec![1, 2, 3, 4, 5, 6])
        );
        assert_eq!(pack_luma(3, 2, 5, &plane[..7]), None);
        // The camera's own size, with CoreVideo's usual 64-byte row alignment.
        assert_eq!(luma_span(640, 480, 640), Some(640 * 480));
        assert_eq!(luma_span(1080, 2, 1088), Some(1088 + 1080));
    }

    #[test]
    fn sizes_a_broken_pipeline_might_report_are_refused() {
        for (w, h, row) in [
            (0, 4, 4),
            (4, 0, 4),
            (4, 4, 3),
            (4, 4, 0),
            (usize::MAX, 4, usize::MAX),
            (4, usize::MAX, 4),
            (usize::MAX, usize::MAX, usize::MAX),
            (MAX_SIDE + 1, 1, MAX_SIDE + 1),
            (1, MAX_SIDE + 1, 1),
            (4, MAX_SIDE, usize::MAX),
            (4, 3, usize::MAX / 2 + 1),
        ] {
            assert_eq!(luma_span(w, h, row), None, "{w}x{h} row {row}");
            assert_eq!(pack_luma(w, h, row, &[0; 64]), None, "{w}x{h} row {row}");
        }
        assert_eq!(pack_luma(640, 480, 640, &[0; 64]), None);
        assert_eq!(pack_luma(1, 1, 1, &[7]), Some(vec![7]));
        assert_eq!(pack_luma(1, 1, usize::MAX, &[7]), Some(vec![7]));
    }

    /// Every small size against every plane length: a frame exactly when all its pixels are
    /// inside the plane, each read from where the row stride says it is, and never a panic.
    #[test]
    fn a_frame_is_produced_only_when_every_pixel_is_inside_the_plane() {
        let plane: Vec<u8> = (0..=255u8).cycle().take(80).collect();
        for w in 0..7 {
            for h in 0..7 {
                for row in 0..11 {
                    for len in 0..plane.len() {
                        let got = pack_luma(w, h, row, &plane[..len]);
                        let fits = w > 0 && h > 0 && row >= w && len >= (h - 1) * row + w;
                        assert_eq!(got.is_some(), fits, "{w}x{h} row {row} len {len}");
                        if let Some(data) = got {
                            assert_eq!(luma_span(w, h, row), Some((h - 1) * row + w));
                            for y in 0..h {
                                for x in 0..w {
                                    assert_eq!(data[y * w + x], plane[y * row + x]);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
