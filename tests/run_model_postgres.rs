//! The run-model cells whose refusal the server judges, on the PostgreSQL
//! server `cargo xtask postgres` starts and whose URL it prints as
//! `APS_POSTGRES_URL`.

use diesel::PgConnection;

#[path = "run_model/bench.rs"]
mod bench;
#[path = "run_model/server.rs"]
mod server;
#[path = "run_model/server_judged.rs"]
mod server_judged;

/// The store every bench of this target acts on.
use server::Server as Store;

/// The connection of [`Store`].
type StoreConnection = PgConnection;
