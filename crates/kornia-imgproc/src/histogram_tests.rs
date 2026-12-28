//! Tests of `compute_histogram` against per-pixel binning.

use crate::histogram::compute_histogram;
use kornia_image::{Image, ImageError, ImageSize};

/// Every bin count must match binning each pixel on its own, on the
/// single-threaded and the threaded path, and add to what `hist` holds.
#[test]
fn compute_histogram_matches_per_pixel_binning() -> Result<(), ImageError> {
    for (width, height) in [(1, 1), (3, 1), (67, 43), (1031, 1021)] {
        let data: Vec<u8> = (0..width * height)
            .map(|i| ((i % 256 * (i % 256) * 31 + i / width * 11) % 256) as u8)
            .collect();
        let mut levels = [0_usize; 256];
        for &pixel in &data {
            levels[usize::from(pixel)] += 1;
        }
        let image = Image::<u8, 1>::new(ImageSize { width, height }, data)?;

        // Every bin count on the small images, a few on the threaded one.
        let step = if width > 1000 { 51 } else { 1 };
        for num_bins in (1..=256).step_by(step) {
            let mut expected = vec![5; num_bins];
            for (level, count) in levels.iter().enumerate() {
                expected[level * num_bins / 256] += count;
            }
            let mut histogram = vec![5; num_bins];
            compute_histogram(&image, &mut histogram, num_bins)?;
            assert_eq!(histogram, expected, "{width}x{height}, {num_bins} bins");
        }
    }

    Ok(())
}

/// Bin of level l with n bins over [0, 256) is floor(l * n / 256).
/// A level that sits exactly on a bin edge belongs to the upper bin.
#[test]
fn histogram_bin_edges_match_integer_rule() -> Result<(), ImageError> {
    let image = Image::<u8, 1>::new(
        ImageSize {
            width: 256,
            height: 1,
        },
        (0..=255u8).collect(),
    )?;
    for num_bins in 1..=256usize {
        let mut hist = vec![0usize; num_bins];
        compute_histogram(&image, &mut hist, num_bins)?;
        let mut expected = vec![0usize; num_bins];
        for level in 0..256usize {
            expected[level * num_bins / 256] += 1;
        }
        assert_eq!(hist, expected, "{num_bins} bins");
    }
    Ok(())
}

#[test]
fn histogram_14_bins_level_128() -> Result<(), ImageError> {
    // 10 pixels of 128 and 6 of 0. 128 * 14 / 256 = 7 exactly.
    let mut data = vec![128u8; 10];
    data.extend([0u8; 6]);
    let image = Image::<u8, 1>::new(
        ImageSize {
            width: 16,
            height: 1,
        },
        data,
    )?;
    let mut hist = vec![0usize; 14];
    compute_histogram(&image, &mut hist, 14)?;
    assert_eq!(hist[7], 10, "hist = {hist:?}");
    assert_eq!(hist[6], 0, "hist = {hist:?}");
    Ok(())
}
