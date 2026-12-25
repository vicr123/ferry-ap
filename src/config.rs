use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct Config {
    pub database_url: String,
    pub listen: Vec<Listen>,
    pub hosts: Hosts
}

#[derive(Deserialize, Clone)]
#[serde(untagged)]
pub enum Listen {
    Port {
        port: u16,
        tls: Option<TlsConfig>
    },
    UnixSocket {
        socket_path: String,
        mode: Option<u32>,
        tls: Option<TlsConfig>
    }
}

#[derive(Deserialize, Clone)]
pub struct TlsConfig {

}

#[derive(Deserialize, Clone)]
pub struct Hosts {
    pub webhost: Vec<String>,
    pub rooms: Vec<String>
}