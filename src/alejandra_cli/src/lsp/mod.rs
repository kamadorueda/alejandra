//! `alejandra lsp`: a Language Server Protocol server over stdio.
//!
//! The files that only compute JSON from text are pure (`position`,
//! `diagnostics`, `code_actions`, `formatting`, `messages`). The files that
//! read, write and keep state are `transport` and `server`.
//! The tests are in `tests/lsp.rs`: messages in `tests/inputs_lsp`, the
//! answers in `tests/output_lsp.txt`.

mod code_actions;
mod diagnostics;
mod formatting;
mod messages;
mod position;
mod server;
mod transport;

pub(crate) fn main() -> ! {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let code = server::run(&mut stdin.lock(), &mut stdout.lock());
    std::process::exit(code);
}
