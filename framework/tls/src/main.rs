//! The helper as a program, beside workerd on a server (framework/server/keeper.sh):
//!
//!   appd-tls <socket> [<file with authorities of your own> [<where it is a copy from>]]
use std::path::Path;

fn main() {
    let mut said = std::env::args().skip(1);
    let Some(socket) = said.next() else { eprintln!("appd-tls <socket> [<file with authorities of your own> [<where it is a copy from>]]"); std::process::exit(2) };
    match appd_tls::starts(Path::new(&socket), appd_tls::Files::on_a_server(said.next().into_iter().map(Into::into).collect(), said.next())) {
        Ok(runs) => runs(),
        Err(why) => { eprintln!("[tls] {why}"); std::process::exit(2) }
    }
}
