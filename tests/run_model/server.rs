//! The PostgreSQL server `cargo xtask postgres` starts, holding one database
//! per bench copied from the template database its URL names.

use std::env;

use diesel::{
    Connection, PgConnection, QueryResult, RunQueryDsl,
    connection::SimpleConnection,
    sql_types::{Bool, Text},
};
use rosetta_uuid::Uuid;

diesel::define_sql_function! {
    /// Sets a session setting, for the transaction alone when `is_local`.
    fn set_config(setting_name: Text, new_value: Text, is_local: Bool) -> Text;
}

/// The role a client request runs as.
const ACTING_ROLE: &str = "app";

/// The settings a request carries beside `app.user_id`, which a user acting
/// on their own device leaves empty.
const UNSET_SETTINGS: [&str; 5] = [
    "app.installation_namespace_id",
    "app.installation_id",
    "app.original_actor_id",
    "app.link_ids",
    "app.verified_email",
];

/// A database of its own on the server, acting as the user
/// [`Server::act_as`] last named.
pub(crate) struct Server {
    connection: PgConnection,
    administration: PgConnection,
    /// The statement dropping the copy, which ends the bench's own
    /// connection to it.
    drop_copy: String,
}

impl Server {
    /// A fresh copy of the template database `APS_POSTGRES_URL` names, with
    /// no acting user.
    ///
    /// # Panics
    ///
    /// Panics when `APS_POSTGRES_URL` is unset or the server refuses to copy
    /// the template or to connect.
    pub(crate) fn new() -> Self {
        let url = env::var("APS_POSTGRES_URL")
            .expect("APS_POSTGRES_URL, which `cargo xtask postgres` prints");
        let (server, template) =
            url.rsplit_once('/').expect("APS_POSTGRES_URL ends with its template database");
        let mut administration = PgConnection::establish(&format!("{server}/postgres"))
            .expect("the server's postgres database");
        let database = format!("run_model_{}", Uuid::new_v4().to_string().replace('-', ""));
        // Diesel has no statement creating a database.
        administration
            .batch_execute(&format!("CREATE DATABASE {database} TEMPLATE {template}"))
            .expect("a copy of the template database");
        let connection =
            PgConnection::establish(&format!("{server}/{database}")).expect("the copied database");
        // Diesel has no statement dropping a database.
        let drop_copy = format!("DROP DATABASE {database} WITH (FORCE)");
        Self { connection, administration, drop_copy }
    }

    /// Makes `user` the caller `app.user_id` names, acting as
    /// [`ACTING_ROLE`], or acts as the server's own superuser.
    ///
    /// # Panics
    ///
    /// Panics when the server refuses the role or a setting.
    pub(crate) fn act_as(&mut self, user: Option<Uuid>) {
        // Diesel has no statement setting the session's role.
        let role = match user {
            Some(_) => format!("SET ROLE {ACTING_ROLE}"),
            None => "RESET ROLE".to_owned(),
        };
        self.connection.batch_execute(&role).expect("the acting role");
        let user = user.map_or_else(String::new, |user| user.to_string());
        let settings = [("app.user_id", user.as_str())]
            .into_iter()
            .chain(UNSET_SETTINGS.map(|setting| (setting, "")));
        for (setting, value) in settings {
            diesel::select(set_config(setting, value, false))
                .execute(&mut self.connection)
                .expect("a request setting");
        }
    }

    /// The connection, for reads as the acting user.
    pub(crate) fn connection(&mut self) -> &mut PgConnection {
        &mut self.connection
    }

    /// Runs `write` as the acting user in one transaction, whose commit runs
    /// the checks the schema defers.
    ///
    /// # Errors
    ///
    /// Returns the error of `write` or of a deferred check, after rolling the
    /// transaction back.
    pub(crate) fn write<T>(
        &mut self,
        write: impl FnOnce(&mut PgConnection) -> QueryResult<T>,
    ) -> QueryResult<T> {
        self.connection.transaction(write)
    }

    /// Runs `delivery` as the server's own superuser in one transaction.
    ///
    /// # Errors
    ///
    /// Returns the error of `delivery`, after rolling the transaction back.
    pub(crate) fn deliver<T>(
        &mut self,
        delivery: impl FnOnce(&mut PgConnection) -> QueryResult<T>,
    ) -> QueryResult<T> {
        self.connection.transaction(|connection| {
            // Diesel has no statement setting the transaction's role.
            connection.batch_execute("SET LOCAL ROLE NONE")?;
            delivery(connection)
        })
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        if let Err(error) = self.administration.batch_execute(&self.drop_copy) {
            eprintln!("{}: {error}", self.drop_copy);
        }
    }
}
