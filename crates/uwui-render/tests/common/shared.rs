//! How a test is written once and runs on every graphics interface.
//!
//! A browser gives a device and an image read back by a promise, for which nothing can wait but an
//! async function. So each shared test is one, listed at the end of its file (`tests!`); what a host
//! gives late is taken by `answer!`, and a native host gives it at once.

/// Makes a test of each async function named, with the attributes before its name, such as
/// `#[should_panic]`: run at once on a native interface, in the browser on the web's. A function that
/// is left out is dead code, which the lints refuse.
macro_rules! tests {
    ($($(#[$($attribute:tt)*])* $name:ident,)*) => {
        mod tests {
            $(
                #[cfg(not(target_family = "wasm"))]
                #[test]
                $(#[$($attribute)*])*
                fn $name() {
                    crate::images::now(super::$name());
                }

                #[cfg(target_family = "wasm")]
                #[wasm_bindgen_test::wasm_bindgen_test]
                $(#[$($attribute)*])*
                async fn $name() {
                    crate::interface::run(super::$name()).await;
                }
            )*
        }
    };
}

/// What a host gives: at once on a native interface, by a promise on the web's.
#[cfg(not(target_family = "wasm"))]
macro_rules! answer {
    ($given:expr) => {
        $given
    };
}

/// What a host gives: at once on a native interface, by a promise on the web's.
#[cfg(target_family = "wasm")]
macro_rules! answer {
    ($given:expr) => {
        $given.await
    };
}
