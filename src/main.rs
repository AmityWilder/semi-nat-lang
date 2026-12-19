#![deny(internal_features)]
#![feature(
    const_trait_impl,
    step_trait,
    const_param_ty_trait,
    const_destruct,
    const_clone,
    const_cmp,
    const_default,
    derive_const,
    const_option_ops,
    min_adt_const_params,
    unsized_const_params,
    adt_const_params,
    const_ops,
    control_flow_into_value
)]

use std::io::{Read, Write};

use crate::lex::{Token, TokenKind, tokenize};

mod lex;
mod math;
mod span;
mod ternary;

fn main() {
    println!("input some text");
    let input = std::iter::from_fn(|| {
        let mut buf = [0; char::MAX_LEN_UTF8];
        let mut len = 0;
        let mut stdin = std::io::stdin().lock();
        loop {
            len += stdin.read(&mut buf[0..1]).expect("failed to read");
            match str::from_utf8(&buf[..len]) {
                Ok(s) => return s.chars().next(),
                Err(e) => {
                    if len == buf.len() {
                        panic!("invalid char: {e}");
                    } else {
                        debug_assert!(len < buf.len());
                    }
                }
            }
        }
    });
    let mut tokens = tokenize(input);
    loop {
        for token in tokens
            .by_ref()
            .take_while(|Token { kind, .. }| !matches!(kind, TokenKind::Para))
        {
            println!("{token:?}");
        }
        println!("interesting.");
        _ = std::io::stdout().flush();
    }
}
