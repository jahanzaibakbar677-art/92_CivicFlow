fn main() {
    // `migrate!` embeds the SQL files, so new migrations must trigger a rebuild.
    println!("cargo:rerun-if-changed=../../migrations");
    // Check queries against the committed .sqlx cache so a fresh clone compiles
    // before the database exists. An explicit SQLX_OFFLINE still wins.
    println!("cargo:rerun-if-env-changed=SQLX_OFFLINE");
    if std::env::var_os("SQLX_OFFLINE").is_none() {
        println!("cargo:rustc-env=SQLX_OFFLINE=true");
    }
}
