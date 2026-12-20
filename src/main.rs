mod config;
mod http;
mod room_broker;

use crate::http::start_web_server;
use ::config::Config;
use clap::Parser;
use clap_verbosity_flag::InfoLevel;
use ferry_ap::multiworld_parsing::Multiworld;
use sqlx::postgres::PgPoolOptions;
use std::fs::File;
use std::io::Read;
use tracing::error;

#[derive(Parser, Debug, Clone)]
#[command(version, about)]
struct Args {
    #[clap(flatten)]
    verbosity: clap_verbosity_flag::Verbosity<InfoLevel>,

    #[clap(short, long)]
    configuration_file: Option<String>,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    tracing_subscriber::fmt()
        .with_target(false)
        .with_max_level(args.verbosity.tracing_level())
        .init();

    let config = {
        let mut config = Config::builder().add_source(::config::Environment::with_prefix("FERRY"));
        if let Some(configuration_file) = &args.configuration_file {
            config = config.add_source(::config::File::with_name(configuration_file));
        }
        match config
            .build()
            .unwrap()
            .try_deserialize::<config::Config>() {
            Ok(config) => config,
            Err(e) => {
                error!("Failed to load configuration: {e}");
                std::process::exit(1);
            }
        }
    };

    let Ok(db) = PgPoolOptions::new()
        .max_connections(32)
        .connect(&config.database_url)
        .await
    else {
        error!("Unable to connect to database");
        std::process::exit(1);
    };

    if let Err(e) = sqlx::migrate!().run(&db).await {
        error!("Failed to run database migrations: {e}");
        std::process::exit(1);
    }

    start_web_server(&config, db).await;

    let mut ap_file = File::open("/home/victor/Documents/Apps/Archipelago/output/AP_36212601253313407143/AP_36212601253313407143.archipelago").unwrap();
    let mut contents = Vec::new();
    ap_file.read_to_end(&mut contents).unwrap();
    let ap_multiworld = Multiworld::new_from_archipelago_file(&contents).unwrap();

    println!("{:?}", ap_multiworld);
}
