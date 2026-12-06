pub const TARGET_PEAK_MB: u32 = 100;

pub fn check_footprint(peak_mb: u32) -> &'static str {
    if peak_mb <= TARGET_PEAK_MB {
        "WITHIN_BUDGET"
    } else {
        "ABOVE_TARGET"
    }
}
