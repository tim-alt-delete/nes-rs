/// Converts bytes to KiB
#[macro_export]
macro_rules! Kilobytes {
    ($count:expr) => {
        ($count) * 1024
    };
}