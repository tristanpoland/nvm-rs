/// The `nvm!` macro lets you run safe code from inside an `unsafe` block.
///
/// Usage:
/// ```rust
/// # use nvm_rs::nvm;
/// unsafe {
///     // do some unsafe work
///     let sum = nvm!({ let a = 2; let b = 3; a + b });
///     assert_eq!(sum, 5);
/// }
/// ```
///
/// The macro works by creating a safe, zero-capture closure and immediately
/// invoking it. This keeps the enclosed code in safe Rust even when called
/// from an `unsafe` context.
#[macro_export]
macro_rules! nvm {
    // block form: `nvm!({ ... })`
    ($block:block) => {{
        (|| $block)()
    }};

    // expression form: `nvm!(expr)`
    ($expr:expr) => {{
        (|| $expr)()
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nvm_runs_safe_code_inside_unsafe() {
        unsafe {
            let v = nvm!({
                let x = 10;
                let y = 32;
                x + y
            });
            assert_eq!(v, 42);

            // also check expression form
            let e = nvm!(5 + 7);
            assert_eq!(e, 12);
        }
    }
}