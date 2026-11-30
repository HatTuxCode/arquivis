// SPDX-License-Identifier: MIT

use super::*;

#[test]
fn usage_shows_used_and_total_in_one_unit() {
    assert_eq!(usage_text(789 * GIGABYTE, 611 * GIGABYTE), "178/789 GB");
    assert_eq!(
        usage_text(1_013_700_000_000, 903_700_000_000),
        "110/1014 GB"
    );
    assert_eq!(usage_text(12 * TERABYTE, 4 * TERABYTE), "8/12 TB");
    assert_eq!(usage_text(GIGABYTE, 2 * GIGABYTE), "0/1 GB");
}
